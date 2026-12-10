import re
import time

import numpy as np
import pytest
import soundfile as sf

from ses_degistirici.audio import recorder as recorder_module
from ses_degistirici.audio.recorder import Recorder

SR = 48000


def push_seconds(rec: Recorder, seconds: float, block: int = 256) -> None:
    chunk = np.full(block, 0.1, dtype=np.float32)
    for _ in range(int(seconds * SR / block)):
        rec.push(chunk)


def test_records_pushed_audio_to_named_wav(tmp_path):
    rec = Recorder(tmp_path / "kayitlar")  # klasör yok → oluşturulur
    path = rec.start()
    assert rec.is_recording
    push_seconds(rec, 1.0)
    assert rec.stop() == path
    assert not rec.is_recording
    assert re.fullmatch(r"\d{4}-\d{2}-\d{2}_\d{2}-\d{2}-\d{2}\.wav", path.name)
    info = sf.info(str(path))
    assert info.samplerate == SR and info.channels == 1
    assert abs(info.frames - SR) <= 256


def test_push_when_not_recording_is_ignored(tmp_path):
    rec = Recorder(tmp_path)
    rec.push(np.zeros(256, dtype=np.float32))
    assert list(tmp_path.iterdir()) == []


def test_elapsed_seconds_counts_pushed_audio(tmp_path):
    rec = Recorder(tmp_path)
    rec.start()
    push_seconds(rec, 0.5)
    assert rec.elapsed_seconds == pytest.approx(0.5, abs=0.01)
    rec.stop()


def test_write_error_stops_recording_and_keeps_valid_file(tmp_path, monkeypatch):
    rec = Recorder(tmp_path)
    path = rec.start()
    push_seconds(rec, 0.3)
    time.sleep(0.2)  # bir kısmı diske yazılsın

    def failing_write(self, data):
        raise OSError(28, "No space left on device")

    monkeypatch.setattr(recorder_module.sf.SoundFile, "write", failing_write)
    push_seconds(rec, 0.3)
    deadline = time.time() + 2
    while rec.is_recording and time.time() < deadline:
        time.sleep(0.02)

    assert not rec.is_recording
    assert rec.error is not None and "Kayıt durdu" in rec.error
    assert sf.info(str(path)).frames > 0


def test_real_libsndfile_write_error_is_reported(tmp_path, monkeypatch):
    # soundfile hata türü OSError değil LibsndfileError (RuntimeError) — gerçek disk hatası.
    rec = Recorder(tmp_path)
    rec.start()

    def failing_write(self, data):
        raise sf.LibsndfileError(2, "Write failed: ")

    monkeypatch.setattr(recorder_module.sf.SoundFile, "write", failing_write)
    push_seconds(rec, 0.2)
    deadline = time.time() + 2
    while rec.is_recording and time.time() < deadline:
        time.sleep(0.02)
    assert not rec.is_recording
    assert rec.error and "Kayıt durdu" in rec.error


def test_start_in_unwritable_folder_raises_friendly_error(tmp_path, monkeypatch):
    def failing_open(*a, **k):
        raise sf.LibsndfileError(2, "Error opening file: ")

    monkeypatch.setattr(recorder_module.sf, "SoundFile", failing_open)
    rec = Recorder(tmp_path)
    with pytest.raises(recorder_module.RecorderError) as exc:
        rec.start()
    assert "Kayıt başlatılamadı" in exc.value.user_message
    assert not rec.is_recording


def test_restart_after_stop_writes_two_valid_files(tmp_path):
    rec = Recorder(tmp_path)
    first = rec.start()
    push_seconds(rec, 0.2)
    rec.stop()
    time.sleep(1.1)  # farklı saniye → farklı ad
    second = rec.start()
    push_seconds(rec, 0.3)
    rec.stop()
    assert first != second
    assert sf.info(str(first)).frames > 0 and sf.info(str(second)).frames > 0


def test_start_never_overwrites_an_existing_file(tmp_path, monkeypatch):
    existing = tmp_path / "2026-01-01_00-00-00.wav"
    existing.write_bytes(b"onceki kayit")
    names = iter([existing, tmp_path / "2026-01-01_00-00-00_2.wav"])
    rec = Recorder(tmp_path)
    monkeypatch.setattr(rec, "_unique_path", lambda: next(names))
    path = rec.start()
    rec.stop()
    assert existing.read_bytes() == b"onceki kayit"
    assert path.name == "2026-01-01_00-00-00_2.wav"
