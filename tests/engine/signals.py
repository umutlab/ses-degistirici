"""Testler için sentetik sinyal üreticileri ve ölçüm yardımcıları."""

import numpy as np


def harmonic(f0: float, seconds: float, sr: int, n_harmonics: int = 20) -> np.ndarray:
    """1/n genlikli harmonik dizi — insan sesine kaba bir benzetme. Tepe ≈ 0.5."""
    t = np.arange(int(seconds * sr)) / sr
    x = np.zeros_like(t)
    for n in range(1, n_harmonics + 1):
        if f0 * n >= sr / 2:
            break
        x += np.sin(2 * np.pi * f0 * n * t) / n
    return (0.5 * x / np.max(np.abs(x))).astype(np.float32)


def dominant_f0(x: np.ndarray, sr: int, lo: float = 60.0, hi: float = 600.0) -> float:
    """lo–hi aralığındaki en güçlü spektral tepenin frekansı (parabolik enterpolasyonlu)."""
    n = 1 << int(np.ceil(np.log2(len(x) * 4)))
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x)), n))
    freqs = np.fft.rfftfreq(n, 1 / sr)
    band = np.where((freqs >= lo) & (freqs <= hi))[0]
    k = band[np.argmax(spec[band])]
    a, b, c = np.log(spec[k - 1 : k + 2] + 1e-12)
    offset = 0.5 * (a - c) / (a - 2 * b + c)
    return float((k + offset) * sr / n)


def centroid(x: np.ndarray, sr: int, max_hz: float = 8000.0) -> float:
    """Konuşma bandında (≤ max_hz) pencerelenmiş spektral ağırlık merkezi."""
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x))))
    freqs = np.fft.rfftfreq(len(x), 1 / sr)
    band = freqs <= max_hz
    return float(np.sum(freqs[band] * spec[band]) / np.sum(spec[band]))
