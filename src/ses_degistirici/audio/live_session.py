"""Canlı oturum: mikrofon → VoiceProcessor → sanal kablo (+ kendini duy, + kayıt).

Ses geri çağrısı kuralları (sounddevice belgeleri): engelleme yok, dosya G/Ç yok,
çıkış tamponu her zaman doldurulur, istisna asla dışarı sızmaz.
"""

import sys

import numpy as np
import sounddevice as sd

from ..engine.presets import VoiceParams
from ..engine.voice_processor import VoiceProcessor
from .devices import Device
from .recorder import Recorder
from .ring_buffer import RingBuffer

SAMPLE_RATE = 48000
BLOCK_SIZE = 256
_MONITOR_BUFFER = SAMPLE_RATE // 2


class AudioError(Exception):
    def __init__(self, user_message: str) -> None:
        super().__init__(user_message)
        self.user_message = user_message


def _friendly(exc: Exception) -> str:
    text = str(exc).lower()
    if "sample rate" in text:
        return ("Cihaz 48 kHz desteklemiyor. Windows Ses ayarlarından cihazın "
                "biçimini 48000 Hz olarak seçin.")
    if "unavailable" in text or "busy" in text or "in use" in text:
        return "Ses cihazı başka bir program tarafından kullanılıyor olabilir."
    return f"Ses cihazı açılamadı: {exc}"


class LiveSession:
    def __init__(
        self,
        processor: VoiceProcessor,
        recorder: Recorder,
        stream_factory=sd.Stream,
        input_factory=sd.InputStream,
        output_factory=sd.OutputStream,
    ) -> None:
        self.processor = processor
        self.recorder = recorder
        self._stream_factory = stream_factory
        self._input_factory = input_factory
        self._output_factory = output_factory
        self._streams: list = []
        self._monitor_ring: RingBuffer | None = None
        self._running = False
        self.input_level = 0.0
        self.output_level = 0.0
        self.last_error: str | None = None

    # ------------------------------------------------------------------ public
    @property
    def is_running(self) -> bool:
        return self._running

    @property
    def latency_ms(self) -> float:
        if not self._streams:
            return 0.0
        latency = self._streams[0].latency
        stream_s = sum(latency) if isinstance(latency, (tuple, list)) else float(latency)
        return stream_s * 1000.0 + self.processor.latency_samples * 1000.0 / SAMPLE_RATE

    def set_params(self, params: VoiceParams) -> None:
        self.processor.set_params(params)

    def start(self, input_dev: Device, output_dev: Device | None, monitor_dev: Device | None) -> None:
        self.stop()
        self.last_error = None
        self.processor.reset()
        common = dict(samplerate=SAMPLE_RATE, blocksize=BLOCK_SIZE, dtype="float32",
                      channels=1, latency="low", finished_callback=self._on_finished)
        if sys.platform == "win32":
            # Paylaşımlı modda 48 kHz olmayan cihazlar (ör. 192 kHz mikrofon) için
            # Windows'un örnekleme hızı dönüştürücüsünü devreye sok.
            common["extra_settings"] = sd.WasapiSettings(auto_convert=True)
        try:
            if output_dev is not None:
                main = self._stream_factory(device=(input_dev.index, output_dev.index),
                                            callback=self._callback, **common)
            else:
                main = self._input_factory(device=input_dev.index,
                                           callback=self._input_callback, **common)
            self._streams = [main]
            if monitor_dev is not None:
                self._monitor_ring = RingBuffer(_MONITOR_BUFFER)
                self._streams.append(self._output_factory(
                    device=monitor_dev.index, callback=self._monitor_callback, **common))
            else:
                self._monitor_ring = None
            for stream in self._streams:
                stream.start()
        except (sd.PortAudioError, OSError, ValueError) as exc:
            self._running = False
            self._close_streams()
            self.last_error = None
            raise AudioError(_friendly(exc)) from exc
        self._running = True  # yalnızca tüm akışlar başladıktan sonra

    def stop(self) -> None:
        self._running = False
        self._close_streams()
        self.input_level = self.output_level = 0.0

    # --------------------------------------------------------- audio callbacks
    def _callback(self, indata, outdata, frames, time, status) -> None:
        try:
            outdata[:, 0] = self._process(indata[:, 0])
        except Exception:  # noqa: BLE001 — geri çağrıdan istisna sızarsa akış ölür
            outdata[:, 0] = 0.0  # gizlilik: gerçek ses asla değiştirilmeden gitmez
            self._note_error()

    def _input_callback(self, indata, frames, time, status) -> None:
        try:
            self._process(indata[:, 0])
        except Exception:  # noqa: BLE001
            self._note_error()

    def _monitor_callback(self, outdata, frames, time, status) -> None:
        ring = self._monitor_ring
        if ring is None:
            outdata.fill(0.0)
        else:
            ring.read_into(outdata[:, 0])

    def _process(self, x: np.ndarray) -> np.ndarray:
        try:
            y = self.processor.process(x)
        except Exception:  # noqa: BLE001 — akış ölmemeli, ama gerçek ses de sızmamalı
            y = np.zeros(len(x), dtype=np.float32)
            self._note_error()
        try:  # yan işler: biri bozulsa bile işlenmiş ses çıkışa gider
            self.recorder.push(y)
            ring = self._monitor_ring
            if ring is not None:
                ring.write(y)
            self.input_level = float(np.sqrt(np.mean(np.square(x))))
            self.output_level = float(np.sqrt(np.mean(np.square(y))))
        except Exception:  # noqa: BLE001
            if self.last_error is None:
                self.last_error = "Kayıt veya kulaklık çıkışında hata oluştu; canlı ses devam ediyor."
        return y

    def _note_error(self) -> None:
        if self.last_error is None:
            self.last_error = ("Ses efekti çalışmadı; gerçek sesiniz gitmesin diye çıkış "
                               "susturuldu. Canlı'yı kapatıp tekrar açın.")

    def _on_finished(self) -> None:
        if self._running:  # kullanıcı durdurmadı → cihaz koptu
            # Önce mesaj, sonra bayrak: arayüz "durdu" görürse mesaj hazır olsun.
            self.last_error = ("Ses cihazı bağlantısı kesildi. Cihazı takıp programı "
                               "yeniden başlatın.")
            self._running = False

    # ----------------------------------------------------------------- private
    def _close_streams(self) -> None:
        streams, self._streams = self._streams, []
        for stream in streams:
            for action in (stream.stop, stream.close):
                try:
                    action()
                except (sd.PortAudioError, OSError):
                    pass  # zaten kapanmış/kopmuş cihaz; kapatmaya devam et


def _smoke() -> int:
    """5 sn: varsayılan mikrofon → varsayılan hoparlör, Kız Sesi. Gecikmeyi yazdırır."""
    import time as _time
    from pathlib import Path
    import tempfile

    from ..engine.presets import Mode, params_for
    from .devices import list_devices, resolve

    devices = list_devices()
    mic, speaker = resolve(devices, None, True), resolve(devices, None, False)
    session = LiveSession(VoiceProcessor(), Recorder(Path(tempfile.gettempdir())))
    session.set_params(params_for(Mode.GIRL, 1.0))
    session.start(mic, speaker, None)
    print(f"{mic.name} → {speaker.name}; gecikme ≈ {session.latency_ms:.1f} ms (kulaklık kullanın)")
    _time.sleep(5)
    session.stop()
    print("hata:", session.last_error)
    return 0


if __name__ == "__main__" and "--smoke" in sys.argv:
    sys.exit(_smoke())
