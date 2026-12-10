import os
import time

import numpy as np
import pytest

from ses_degistirici.engine.presets import VoiceParams
from ses_degistirici.engine.voice_processor import VoiceProcessor
from tests.engine.signals import centroid, dominant_f0, harmonic

SR = 48000


def run(proc: VoiceProcessor, x: np.ndarray, block: int = 256) -> np.ndarray:
    return np.concatenate([proc.process(x[i : i + block]) for i in range(0, len(x), block)])


def test_output_length_equals_input_for_ragged_blocks():
    p = VoiceProcessor()
    x = harmonic(150, 0.5, SR)
    out = np.concatenate([p.process(x[:100]), p.process(x[100:1337]), p.process(x[1337:])])
    assert out.shape == x.shape and out.dtype == np.float32


def test_identity_params_pass_through_with_latency():
    p = VoiceProcessor()
    x = harmonic(150, 1.0, SR)
    y = run(p, x)
    L = p.latency_samples
    assert np.max(np.abs(y[L + SR // 10 :] - x[SR // 10 : len(x) - L])) < 0.02


@pytest.mark.parametrize("semitones", [-5, 4, 6])
def test_pitch_shift_accuracy_within_3_percent(semitones):
    p = VoiceProcessor()
    p.set_params(VoiceParams(semitones, 1.0))
    y = run(p, harmonic(150, 1.0, SR))[SR // 4 :]
    assert dominant_f0(y, SR) == pytest.approx(150 * 2 ** (semitones / 12), rel=0.03)


def test_formant_ratio_moves_spectral_centroid_up():
    base, shifted = VoiceProcessor(), VoiceProcessor()
    shifted.set_params(VoiceParams(0.0, 1.2))
    x = harmonic(150, 1.0, SR)
    assert centroid(run(shifted, x)[SR // 4 :], SR) > centroid(run(base, x)[SR // 4 :], SR) * 1.08


def test_output_never_clips_and_has_no_nan():
    p = VoiceProcessor()
    p.set_params(VoiceParams(6.0, 1.2))
    y = run(p, harmonic(150, 1.0, SR) * 1.5)
    assert np.isfinite(y).all() and np.max(np.abs(y)) <= 1.0


def test_silence_stays_silent():
    p = VoiceProcessor()
    p.set_params(VoiceParams(6.0, 1.2))
    y = run(p, np.zeros(SR // 2, dtype=np.float32))
    assert np.isfinite(y).all() and np.max(np.abs(y)) < 1e-4


def test_algorithmic_latency_within_budget():
    assert VoiceProcessor().latency_samples / SR <= 0.025


def test_reset_clears_state():
    p = VoiceProcessor()
    p.set_params(VoiceParams(6.0, 1.2))
    run(p, harmonic(150, 0.2, SR))
    p.reset()
    assert np.max(np.abs(p.process(np.zeros(256, dtype=np.float32)))) == 0.0


def test_block_processing_is_fast_enough():
    p = VoiceProcessor()
    p.set_params(VoiceParams(6.0, 1.2))
    x = harmonic(150, 2.0, SR)
    t = time.perf_counter()
    run(p, x)
    elapsed = time.perf_counter() - t
    assert elapsed < 2.0 * float(os.environ.get("PERF_BUDGET", "0.5"))


def test_loud_input_is_limited_below_full_scale():
    p = VoiceProcessor()
    p.set_params(VoiceParams(6.0, 1.2))
    y = run(p, harmonic(150, 1.0, SR) * 3.0)  # tepe ≈ 1.5
    assert np.max(np.abs(y)) <= 1.0
    assert np.max(np.abs(y)) > 0.9


def test_man_mode_lowers_pitch_more_than_deep_without_clipping():
    from ses_degistirici.engine.presets import Mode, params_for
    x = harmonic(150.0, 1.5, SR)
    f0 = {}
    for mode in (Mode.DEEP, Mode.MAN):
        p = VoiceProcessor(SR)
        p.set_params(params_for(mode, 1.0))
        y = run(p, x)
        assert np.all(np.isfinite(y)) and np.max(np.abs(y)) <= 1.0
        f0[mode] = dominant_f0(y[SR // 2:], SR)
    assert f0[Mode.MAN] == pytest.approx(150.0 * 2 ** (-8 / 12), rel=0.03)
    assert f0[Mode.MAN] < f0[Mode.DEEP]
