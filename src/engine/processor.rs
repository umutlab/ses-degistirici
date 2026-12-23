//! Canlı ses işlemcisi: temizleme → perde/formant kaydırma → ses düzeyi eşleme → sınırlayıcı.

use super::SAMPLE_RATE;
use super::presets::VoiceParams;
use super::shifter::Shifter;

const LIMIT_KNEE: f32 = 0.85;
const CROSSFADE_STEP: f32 = 1.0 / (SAMPLE_RATE as f32 * 0.015);
const LOUDNESS_STEP: f32 = 1.0 / (SAMPLE_RATE as f32 * 0.15);
/// Bu enerjinin altında (≈ -56 dBFS) düzey eşleme durur; yoksa sessizlikte gürültü yükseltilirdi.
const LOUDNESS_GATE: f32 = 2.5e-6;

pub struct VoiceProcessor {
    shifter: Shifter,
    high_pass: HighPass,
    params: VoiceParams,
    /// Kaydırılmış sesin payı: 0 = dokunulmamış ses, 1 = değiştirilmiş ses.
    wet: f32,
    power_in: f32,
    power_out: f32,
    make_up: f32,
}

impl Default for VoiceProcessor {
    fn default() -> Self {
        Self::new(VoiceParams::IDENTITY)
    }
}

impl VoiceProcessor {
    /// İşlemci verilen ayarla doğrudan başlar: değiştirilmiş mod seçiliyken ilk milisaniyelerde
    /// bile gerçek ses dışarı gitmez.
    pub fn new(params: VoiceParams) -> Self {
        VoiceProcessor {
            shifter: Shifter::new(),
            high_pass: HighPass::new(55.0),
            params,
            wet: if params.is_identity() { 0.0 } else { 1.0 },
            power_in: 0.0,
            power_out: 0.0,
            make_up: 1.0,
        }
    }

    pub fn set_params(&mut self, params: VoiceParams) {
        self.params = params;
    }

    /// Konuşanın anlık perdesi (Hz); perdesiz ses veya sessizlikte `None`.
    pub fn pitch_hz(&self) -> Option<f32> {
        self.shifter.pitch_hz()
    }

    pub fn latency_samples(&self) -> f32 {
        if self.params.is_identity() { 0.0 } else { self.shifter.latency_samples(self.params) }
    }

    /// Bloğu yerinde işler. Bellek ayırmaz, kilit almaz; blok boyu serbesttir.
    pub fn process(&mut self, block: &mut [f32]) {
        let target = if self.params.is_identity() { 0.0 } else { 1.0 };
        for sample in block {
            let dry = if sample.is_finite() { sample.clamp(-4.0, 4.0) } else { 0.0 };
            let x = self.high_pass.process(dry);
            let shifted = self.shifter.process(x, self.params);
            let wet_signal = self.match_loudness(x, shifted);
            self.wet += (target - self.wet).clamp(-CROSSFADE_STEP, CROSSFADE_STEP);
            *sample = soft_limit(dry + (wet_signal - dry) * self.wet);
        }
    }

    /// Perde kaydırma ses gücünü değiştirir; çıkışı girişle aynı yükseklikte tutar (±6 dB).
    fn match_loudness(&mut self, x: f32, y: f32) -> f32 {
        if x * x > LOUDNESS_GATE || self.power_in > LOUDNESS_GATE {
            self.power_in += (x * x - self.power_in) * LOUDNESS_STEP;
            self.power_out += (y * y - self.power_out) * LOUDNESS_STEP;
        }
        if self.power_in > LOUDNESS_GATE && self.power_out > LOUDNESS_GATE {
            let wanted = (self.power_in / self.power_out).sqrt().clamp(0.5, 2.0);
            self.make_up += (wanted - self.make_up) * LOUDNESS_STEP * 2.0;
        }
        y * self.make_up
    }
}

/// |x| ≤ diz noktasına dokunmaz; üstünü tanh ile 1,0'ın altına sıkıştırır.
fn soft_limit(x: f32) -> f32 {
    let excess = x.abs() - LIMIT_KNEE;
    if excess <= 0.0 {
        return x;
    }
    let room = 1.0 - LIMIT_KNEE;
    ((LIMIT_KNEE + room * (excess / room).tanh()).min(0.9999)).copysign(x)
}

/// İkinci derece Butterworth yüksek geçiren: masa/fan uğultusu perde takibini bozmasın.
struct HighPass {
    b0: f32,
    a1: f32,
    a2: f32,
    s1: f32,
    s2: f32,
}

impl HighPass {
    fn new(hz: f32) -> Self {
        let w = std::f32::consts::TAU * hz / SAMPLE_RATE as f32;
        let alpha = w.sin() * std::f32::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        HighPass { b0: (1.0 + w.cos()) * 0.5 / a0, a1: -2.0 * w.cos() / a0, a2: (1.0 - alpha) / a0, s1: 0.0, s2: 0.0 }
    }

    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.s1;
        // 1e-20 altı değerler sıfırlanır: sessizlikte alt-normal sayılar işlemciyi yavaşlatmasın.
        let flush = |v: f32| if v.abs() < 1e-20 { 0.0 } else { v };
        self.s1 = flush(-2.0 * self.b0 * x - self.a1 * y + self.s2);
        self.s2 = flush(self.b0 * x - self.a2 * y);
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::presets::Mode;
    use crate::testing::{formant_peak, fundamental, noise, rms, voice};

    const SR: usize = SAMPLE_RATE;

    fn run(params: VoiceParams, x: &[f32]) -> Vec<f32> {
        let mut p = VoiceProcessor::new(params);
        let mut y = x.to_vec();
        y.chunks_mut(480).for_each(|c| p.process(c));
        y
    }

    #[test]
    fn identity_is_bit_exact_and_instant() {
        let x = voice(150.0, 0.5);
        assert_eq!(run(VoiceParams::IDENTITY, &x), x);
    }

    #[test]
    fn every_mode_hits_its_target_pitch() {
        for hz in [90.0, 120.0, 180.0, 240.0] {
            for mode in [Mode::Man, Mode::Deep, Mode::Thin, Mode::Girl] {
                let params = mode.params(1.0);
                let y = run(params, &voice(hz, 1.0));
                let want = hz * params.pitch_ratio();
                let got = fundamental(&y[SR / 3..]);
                assert!((got / want - 1.0).abs() < 0.01, "{mode:?} {hz} Hz: {want} yerine {got}");
            }
        }
    }

    #[test]
    fn pitch_alone_does_not_move_the_formant() {
        // "Sincap sesi" olmamasının ölçüsü: perde değişir, formant yerinde kalır.
        let x = voice(120.0, 1.0);
        let before = formant_peak(&x[SR / 3..]);
        let y = run(VoiceParams { semitones: 6.0, formant: 1.0 }, &x);
        let after = formant_peak(&y[SR / 3..]);
        assert!((after / before - 1.0).abs() < 0.10, "{before} → {after}");
    }

    #[test]
    fn formant_ratio_moves_the_formant() {
        let x = voice(120.0, 1.0);
        let before = formant_peak(&x[SR / 3..]);
        for ratio in [0.8, 1.2] {
            let y = run(VoiceParams { semitones: 0.0, formant: ratio }, &x);
            let moved = formant_peak(&y[SR / 3..]) / before;
            assert!((moved / ratio - 1.0).abs() < 0.10, "oran {ratio}, ölçülen {moved}");
        }
    }

    #[test]
    fn loudness_is_preserved() {
        for signal in [voice(110.0, 1.5), voice(210.0, 1.5), noise(1.5, 0.1)] {
            for mode in [Mode::Man, Mode::Deep, Mode::Thin, Mode::Girl] {
                let y = run(mode.params(1.0), &signal);
                let db = 20.0 * (rms(&y[SR..]) / rms(&signal[SR..])).log10();
                assert!(db.abs() < 2.0, "{mode:?}: {db:.1} dB");
            }
        }
    }

    #[test]
    fn never_clips_or_produces_nan() {
        let mut x: Vec<f32> = voice(150.0, 0.5).iter().map(|v| v * 5.0).collect();
        x[5000] = f32::NAN;
        x[6000] = f32::INFINITY;
        x[7000] = -1e30;
        for mode in Mode::ALL {
            assert!(run(mode.params(1.0), &x).iter().all(|v| v.is_finite() && v.abs() < 1.0), "{mode:?}");
        }
    }

    #[test]
    fn silence_stays_silent_after_speech() {
        let mut x = voice(150.0, 0.5);
        x.resize(SR, 0.0);
        let y = run(Mode::Girl.params(1.0), &x);
        assert!(rms(&y[SR * 3 / 4..]) < 1e-5);
    }

    #[test]
    fn block_size_does_not_change_the_result() {
        let x = voice(150.0, 0.3);
        let mut p = VoiceProcessor::new(Mode::Girl.params(1.0));
        let mut y = x.clone();
        let (a, b) = y.split_at_mut(1337);
        a.chunks_mut(7).for_each(|c| p.process(c));
        p.process(b);
        assert_eq!(y, run(Mode::Girl.params(1.0), &x));
    }

    #[test]
    fn real_voice_never_leaks_when_starting_in_a_changed_mode() {
        let x = voice(150.0, 0.2);
        let y = run(Mode::Girl.params(1.0), &x);
        // İlk milisaniyede kaydırıcı daha ses üretmemiştir; çıkış sessiz olmalı.
        assert!(y[..48].iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn switching_modes_does_not_click() {
        let x = voice(130.0, 2.0);
        let biggest_step = |y: &[f32]| y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        let steady = Mode::ALL.iter().map(|m| biggest_step(&run(m.params(1.0), &x)[SR / 2..])).fold(0.0, f32::max);
        let mut p = VoiceProcessor::default();
        let mut y = x.clone();
        for (i, block) in y.chunks_mut(480).enumerate() {
            p.set_params(Mode::ALL[i / 10 % 5].params(1.0));
            p.process(block);
        }
        assert!(biggest_step(&y[SR / 2..]) < steady * 1.6);
    }

    #[test]
    fn latency_is_low_and_reported_honestly() {
        // Zarfı aniden yükselen ses: çıkışın yükselişi ile girişinki arasındaki fark ölçülür.
        let mut x = voice(120.0, 1.0);
        x[..SR / 2].iter_mut().for_each(|v| *v *= 0.05);
        let mut p = VoiceProcessor::new(Mode::Girl.params(1.0));
        let mut y = x.clone();
        p.process(&mut y);
        let onset = (SR / 2..SR).find(|&i| rms(&y[i - 96..i + 96]) > 0.4 * rms(&x[SR * 3 / 4..])).expect("yükseliş");
        let measured = (onset - SR / 2) as f32;
        assert!(measured < 0.030 * SR as f32, "{measured} örnek");
        assert!(p.latency_samples() < 0.030 * SR as f32);
    }

    #[test]
    fn runs_far_faster_than_real_time() {
        let x = voice(100.0, 5.0);
        let start = std::time::Instant::now();
        run(Mode::Man.params(1.0), &x);
        assert!(start.elapsed().as_secs_f32() < 1.0, "{:?}", start.elapsed());
    }
}
