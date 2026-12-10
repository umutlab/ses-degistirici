import pytest

from ses_degistirici.engine.presets import Mode, VoiceParams, params_for


def test_full_intensity_matches_spec():
    assert params_for(Mode.DEEP, 1.0) == VoiceParams(-5.0, 0.85)
    assert params_for(Mode.THIN, 1.0) == VoiceParams(4.0, 1.08)
    assert params_for(Mode.GIRL, 1.0) == VoiceParams(6.0, 1.20)


def test_off_and_zero_intensity_are_identity():
    assert params_for(Mode.OFF, 1.0) == VoiceParams(0.0, 1.0)
    assert params_for(Mode.GIRL, 0.0) == VoiceParams(0.0, 1.0)


def test_half_intensity_is_linear():
    p = params_for(Mode.GIRL, 0.5)
    assert p.pitch_semitones == pytest.approx(3.0)
    assert p.formant_ratio == pytest.approx(1.10)


def test_intensity_is_clamped():
    assert params_for(Mode.DEEP, 2.0) == params_for(Mode.DEEP, 1.0)
    assert params_for(Mode.DEEP, -1.0) == params_for(Mode.OFF, 1.0)


def test_man_mode_is_the_deepest_full_strength_voice():
    assert params_for(Mode.MAN, 1.0) == VoiceParams(-8.0, 0.80)
    for k in (0.3, 0.7, 1.0):
        man, deep = params_for(Mode.MAN, k), params_for(Mode.DEEP, k)
        assert man.pitch_semitones < deep.pitch_semitones
        assert man.formant_ratio < deep.formant_ratio
