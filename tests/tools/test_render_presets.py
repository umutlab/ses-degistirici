import numpy as np
import soundfile as sf

from tools.render_presets import render_presets


def test_renders_three_mono_48k_files_from_stereo_44k(tmp_path):
    sr_in = 44100
    t = np.arange(sr_in) / sr_in
    mono = 0.3 * np.sin(2 * np.pi * 150 * t)
    src = tmp_path / "ses.wav"
    sf.write(src, np.stack([mono, mono], axis=1), sr_in)

    outputs = render_presets(src, tmp_path / "cikti")

    assert [p.name for p in outputs] == ["ses_erkek.wav", "ses_kalin.wav", "ses_ince.wav", "ses_kiz.wav"]
    for path in outputs:
        info = sf.info(path)
        assert info.samplerate == 48000 and info.channels == 1
        assert abs(info.duration - 1.0) < 0.01


def test_record_mode_records_from_microphone_then_renders(tmp_path, monkeypatch):
    import tools.render_presets as rp

    calls = {}

    def fake_rec(frames, samplerate, channels, dtype):
        calls["frames"] = frames
        return np.full((frames, channels), 0.1, dtype=np.float32)

    monkeypatch.setattr(rp.sd, "rec", fake_rec)
    monkeypatch.setattr(rp.sd, "wait", lambda: None)

    assert rp.main(["render_presets.py", "--kaydet", str(tmp_path)]) == 0
    assert calls["frames"] == 10 * 48000
    assert sorted(p.name for p in tmp_path.iterdir()) == [
        "kaydim.wav", "kaydim_erkek.wav", "kaydim_ince.wav", "kaydim_kalin.wav", "kaydim_kiz.wav"]
