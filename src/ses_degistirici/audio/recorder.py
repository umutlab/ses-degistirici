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


class Recorder:
    def __init__(self, folder: Path, sample_rate: int = 48000) -> None:
        self.folder = Path(folder)
        self.sample_rate = sample_rate
        self.error: str | None = None
        self._ring = RingBuffer(sample_rate * _BUFFER_SECONDS)
        self._recording = False
        self._samples = 0
        self._path: Path | None = None
        self._file: sf.SoundFile | None = None
        self._stop = threading.Event()
        self._thread: threading.Thread | None = None

    @property
    def is_recording(self) -> bool:
        return self._recording

    @property
    def elapsed_seconds(self) -> float:
        return self._samples / self.sample_rate

    def start(self) -> Path:
        if self._recording:
            return self._path
        self.folder.mkdir(parents=True, exist_ok=True)
        self._path = self._unique_path()
        self._file = sf.SoundFile(
            str(self._path), "w", samplerate=self.sample_rate, channels=1, subtype="PCM_16"
        )
        self.error = None
        self._samples = 0
        self._ring = RingBuffer(self.sample_rate * _BUFFER_SECONDS)
        self._stop.clear()
        self._recording = True
        self._thread = threading.Thread(target=self._writer_loop, name="recorder", daemon=True)
        self._thread.start()
        return self._path

    def push(self, block: np.ndarray) -> None:
        if self._recording:
            self._ring.write(block)
            self._samples += len(block)

    def stop(self) -> Path | None:
        self._recording = False
        self._stop.set()
        if self._thread is not None:
            self._thread.join(timeout=2.0)
            self._thread = None
        return self._path

    # ----------------------------------------------------------------- private
    def _unique_path(self) -> Path:
        stem = datetime.now().strftime("%Y-%m-%d_%H-%M-%S")
        path = self.folder / f"{stem}.wav"
        counter = 2
        while path.exists():
            path = self.folder / f"{stem}_{counter}.wav"
            counter += 1
        return path

    def _writer_loop(self) -> None:
        try:
            while not self._stop.wait(_DRAIN_INTERVAL_S):
                self._drain()
            self._drain()
        except OSError as exc:
            self.error = f"Kayıt durdu: dosyaya yazılamadı ({exc.strerror or exc})."
            self._recording = False
        finally:
            if self._file is not None:
                self._file.close()
                self._file = None

    def _drain(self) -> None:
        n = self._ring.available
        if n:
            buf = np.empty(n, dtype=np.float32)
            self._ring.read_into(buf)
            self._file.write(buf)
