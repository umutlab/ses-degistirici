"""Akış uyumlu perde + formant kaydırıcı.

Yöntem (tasarım belgesi §7):
  1. Girdi `hop` örneklik adımlarla, `frame_size` uzunluğunda pencerelenir (STFT).
  2. Kepstrumla düzgün spektral zarf E(f) çıkarılır → ses rengi (formantlar).
  3. |X| / E = ince yapı (perde harmonikleri). Faz vokoder ile her bin'in gerçek
     frekansı bulunur ve perde oranıyla çarpılarak yeni bin'e taşınır.
  4. Zarf formant oranıyla esnetilir: E_new(f) = E(f / oran).
  5. Yeni genlik = ince yapı × E_new, faz biriktirilerek sentezlenir, örtüştür-ekle.
Perde ve ses rengi ayrı ayarlandığı için kız sesi "sincap sesi"ne dönüşmez.

Gecikme tam olarak `frame_size` örnektir (1024 @ 48 kHz ≈ 21.3 ms).
"""

import numpy as np

from .presets import IDENTITY, VoiceParams

_LIFTER = 60  # kepstral zarf katsayısı (1.25 ms) — 400 Hz perde periyodunun yarısı; formantları ayırır
_LIMIT_KNEE = 0.95
_EPS = 1e-9


class VoiceProcessor:
    def __init__(self, sample_rate: int = 48000, frame_size: int = 1024, hop: int = 256) -> None:
        if frame_size % hop != 0 or frame_size // hop < 4:
            raise ValueError("frame_size, hop'un en az 4 katı olmalı")
        self.sample_rate = sample_rate
        self.frame_size = frame_size
        self.hop = hop
        self._params: VoiceParams = IDENTITY

        n_bins = frame_size // 2 + 1
        # sqrt-Hann analiz + sentez → çarpım Hann; hop = N/4 iken toplam 2.0.
        self._window = np.sqrt(np.hanning(frame_size + 1)[:-1]).astype(np.float64)
        self._ola_gain = hop / (frame_size * 0.5)
        self._bins = np.arange(n_bins, dtype=np.float64)
        self._expected = 2.0 * np.pi * hop * self._bins / frame_size
        self.reset()

    # ------------------------------------------------------------------ public
    @property
    def latency_samples(self) -> int:
        return self.frame_size

    def set_params(self, params: VoiceParams) -> None:
        """Ses iş parçacığından bağımsız çağrılabilir: tek referans ataması atomiktir."""
        self._params = params

    def reset(self) -> None:
        n_bins = self.frame_size // 2 + 1
        self._frame = np.zeros(self.frame_size, dtype=np.float64)
        self._accum = np.zeros(self.frame_size, dtype=np.float64)
        self._pending = np.zeros(self.hop, dtype=np.float64)
        self._pending_len = 0
        # Çıkış FIFO'su `hop` sıfırla başlar → process() her zaman aynı uzunluk döndürür.
        self._out = np.zeros(self.frame_size * 4, dtype=np.float32)
        self._out_len = self.hop
        self._last_phase = np.zeros(n_bins, dtype=np.float64)
        self._sum_phase = np.zeros(n_bins, dtype=np.float64)
        self._was_identity = True

    def process(self, block: np.ndarray) -> np.ndarray:
        x = np.asarray(block, dtype=np.float64).reshape(-1)
        pos = 0
        while pos < len(x):
            take = min(self.hop - self._pending_len, len(x) - pos)
            self._pending[self._pending_len : self._pending_len + take] = x[pos : pos + take]
            self._pending_len += take
            pos += take
            if self._pending_len == self.hop:
                self._process_hop()
                self._pending_len = 0
        return self._pop(len(x))

    # ----------------------------------------------------------------- private
    def _pop(self, n: int) -> np.ndarray:
        out = self._out[:n].copy()
        remaining = self._out_len - n
        self._out[:remaining] = self._out[n : self._out_len]
        self._out_len = remaining
        return out

    def _push(self, samples: np.ndarray) -> None:
        end = self._out_len + len(samples)
        if end > len(self._out):  # büyük blok gelirse büyüt (nadir)
            grown = np.zeros(end * 2, dtype=np.float32)
            grown[: self._out_len] = self._out[: self._out_len]
            self._out = grown
        self._out[self._out_len : end] = samples
        self._out_len = end

    def _process_hop(self) -> None:
        h = self.hop
        self._frame[:-h] = self._frame[h:]
        self._frame[-h:] = self._pending

        spectrum = np.fft.rfft(self._frame * self._window)
        params = self._params
        if params.is_identity:
            self._last_phase = np.angle(spectrum)
            self._was_identity = True
        else:
            spectrum = self._transform(spectrum, params)

        y = np.fft.irfft(spectrum, self.frame_size) * self._window * self._ola_gain
        self._accum += y
        self._push(_soft_limit(self._accum[:h]).astype(np.float32))
        self._accum[:-h] = self._accum[h:]
        self._accum[-h:] = 0.0

    def _transform(self, spectrum: np.ndarray, params: VoiceParams) -> np.ndarray:
        n_bins = len(spectrum)
        magnitude = np.abs(spectrum)
        phase = np.angle(spectrum)

        if self._was_identity:  # faz birikimini mevcut fazdan başlat → tık olmasın
            self._sum_phase = phase.copy()
            self._last_phase = phase.copy()
            self._was_identity = False

        # Faz vokoder analizi: her bin'in gerçek frekansı (bin birimiyle).
        delta = phase - self._last_phase - self._expected
        self._last_phase = phase
        delta = np.mod(delta + np.pi, 2.0 * np.pi) - np.pi
        true_bin = self._bins + delta * self.frame_size / (2.0 * np.pi * self.hop)

        envelope = self._envelope(magnitude)
        fine = magnitude / envelope

        # İnce yapıyı perde oranıyla taşı.
        ratio = 2.0 ** (params.pitch_semitones / 12.0)
        target = np.rint(self._bins * ratio).astype(np.int64)
        valid = target < n_bins
        shifted_mag = np.zeros(n_bins)
        shifted_freq = np.zeros(n_bins)
        np.add.at(shifted_mag, target[valid], fine[valid])
        shifted_freq[target[valid]] = true_bin[valid] * ratio

        # Zarfı formant oranıyla esnet.
        new_envelope = np.interp(self._bins / params.formant_ratio, self._bins, envelope)

        self._sum_phase += 2.0 * np.pi * self.hop * shifted_freq / self.frame_size
        return shifted_mag * new_envelope * np.exp(1j * self._sum_phase)

    def _envelope(self, magnitude: np.ndarray) -> np.ndarray:
        cepstrum = np.fft.irfft(np.log(magnitude + _EPS), self.frame_size)
        cepstrum[_LIFTER:-_LIFTER + 1] = 0.0
        return np.exp(np.fft.rfft(cepstrum).real)


def _soft_limit(x: np.ndarray) -> np.ndarray:
    """|x| ≤ 0.95'e dokunmaz; üstünü tanh ile 1.0'ın altına sıkıştırır."""
    over = np.abs(x) > _LIMIT_KNEE
    if not over.any():
        return x
    out = x.copy()
    headroom = 1.0 - _LIMIT_KNEE
    excess = np.abs(x[over]) - _LIMIT_KNEE
    out[over] = np.sign(x[over]) * (_LIMIT_KNEE + headroom * np.tanh(excess / headroom) * 0.999)
    return out
