"""Değiştirilmiş sesi WAV'a kaydeder.

`push()` ses iş parçacığından çağrılır ve yalnızca halka tampona yazar; dosyaya
yazma ayrı bir iş parçacığında yapılır (ses geri çağrısında dosya G/Ç yok).
"""

import threading
from datetime import datetime
from pathlib import Path

import numpy as np
import soundfile as sf

from .ring_buffer import RingBuffer

_DRAIN_INTERVAL_S = 0.05
_BUFFER_SECONDS = 10
_JOIN_TIMEOUT_S = 5.0
_MAX_NAME_TRIES = 100


class RecorderError(Exception):
    def __init__(self, user_message: str) -> None:
        super().__init__(user_message)
        self.user_message = user_message


class Recorder:
    def __init__(self, folder: Path, sample_rate: int = 48000) -> None:
        self.folder = Path(folder)
        self.sample_rate = sample_rate
        self.error: str | None = None
        self._ring = RingBuffer(sample_rate * _BUFFER_SECONDS)
        self._recording = False
        self._samples = 0
        self._path: Path | None = None
        self._stop = threading.Event()
        self._thread: threading.Thread | None = None

    @property
    def is_recording(self) -> bool:
        return self._recording

    @property
    def elapsed_seconds(self) -> float:
        return self._samples / self.sample_rate

    def start(self) -> Path:
        """Yeni kayıt açar. Açılamazsa `RecorderError` (Türkçe mesajlı) fırlatır."""
        if self._recording:
            return self._path
        self._join_previous()
        try:
            self.folder.mkdir(parents=True, exist_ok=True)
            path, file = self._open_new_file()
        except (OSError, sf.SoundFileError) as exc:
            raise RecorderError(
                f"Kayıt başlatılamadı: {self.folder} klasörüne yazılamıyor. "
                "Klasör izinlerini veya Windows 'Denetimli klasör erişimi' ayarını kontrol edin."
            ) from exc
        self._path = path
        self.error = None
        self._samples = 0
        # Her kayıt kendi tamponu, dosyası ve durdurma bayrağıyla çalışır: eski bir
        # yazıcı iş parçacığı yenisinin dosyasına asla dokunamaz.
        self._ring = RingBuffer(self.sample_rate * _BUFFER_SECONDS)
        self._stop = threading.Event()
        self._recording = True
        self._thread = threading.Thread(
            target=self._writer_loop, args=(file, self._ring, self._stop),
            name="recorder", daemon=True,
        )
        self._thread.start()
        return path

    def push(self, block: np.ndarray) -> None:
        if self._recording:
            self._ring.write(block)
            self._samples += len(block)

    def stop(self) -> Path | None:
        was_recording = self._recording or self._thread is not None
        self._recording = False
        self._stop.set()
        self._join_previous()
        return self._path if was_recording else None

    # ----------------------------------------------------------------- private
    def _open_new_file(self) -> tuple[Path, sf.SoundFile]:
        """Dosyayı özel oluşturma ("x") kipinde açar: var olan dosya asla ezilmez,
        önceden konmuş bağlantı üzerinden yazılmaz; ad çakışırsa sonraki ad denenir."""
        for _ in range(_MAX_NAME_TRIES):
            path = self._unique_path()
            try:
                raw = open(path, "xb")  # noqa: SIM115 — SoundFile kapatır
            except FileExistsError:
                continue
            try:
                return path, sf.SoundFile(raw, "w", samplerate=self.sample_rate, channels=1,
                                          subtype="PCM_16", format="WAV", closefd=True)
            except BaseException:
                raw.close()
                path.unlink(missing_ok=True)
                raise
        raise OSError("benzersiz kayıt dosyası adı bulunamadı")

    def _unique_path(self) -> Path:
        stem = datetime.now().strftime("%Y-%m-%d_%H-%M-%S")
        path = self.folder / f"{stem}.wav"
        counter = 2
        while path.exists():
            path = self.folder / f"{stem}_{counter}.wav"
            counter += 1
        return path

    def _join_previous(self) -> None:
        if self._thread is not None:
            self._thread.join(timeout=_JOIN_TIMEOUT_S)
            self._thread = None

    def _writer_loop(self, file: sf.SoundFile, ring: RingBuffer, stop: threading.Event) -> None:
        try:
            while not stop.wait(_DRAIN_INTERVAL_S):
                _drain(ring, file)
            _drain(ring, file)
        except (OSError, sf.SoundFileError, AssertionError):
            # Önce hata, sonra bayrak: arayüz "durdu" görürse mesaj hazır olsun.
            self.error = "Kayıt durdu: dosyaya yazılamadı (disk dolu veya erişim engellendi)."
            self._recording = False
        finally:
            try:
                file.close()
            except (OSError, sf.SoundFileError):
                pass  # başlık yazılamadı; yukarıdaki hata zaten bildirildi


def _drain(ring: RingBuffer, file: sf.SoundFile) -> None:
    n = ring.available
    if n:
        buf = np.empty(n, dtype=np.float32)
        ring.read_into(buf)
        file.write(buf)
