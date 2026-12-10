import sounddevice as sd

from ses_degistirici import __main__ as entry


def test_create_window_survives_missing_audio_system(qtbot, monkeypatch, tmp_path):
    monkeypatch.setenv("APPDATA", str(tmp_path))

    def broken(*a, **k):
        raise sd.PortAudioError("no host api")

    monkeypatch.setattr(entry, "list_devices", broken)
    win = entry.create_window(recordings_dir=tmp_path / "kayit")
    qtbot.addWidget(win)
    assert win.input_combo.count() == 0
    assert win.cable_warning.isVisibleTo(win)


def test_default_recordings_dir_is_in_documents():
    assert entry.default_recordings_dir().name == "Ses Değiştirici"
