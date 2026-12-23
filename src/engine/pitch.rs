//! Perde takibi: 12 kHz'e indirilmiş sinyalde normalleştirilmiş kare fark (NSDF, McLeod).

use super::SAMPLE_RATE;

const DECIMATION: usize = 4;
const RATE: f32 = (SAMPLE_RATE / DECIMATION) as f32;
const MIN_HZ: f32 = 65.0;
const MAX_HZ: f32 = 600.0;
const MIN_LAG: usize = (RATE / MAX_HZ) as usize;
const MAX_LAG: usize = (RATE / MIN_HZ) as usize + 1;
const WINDOW: usize = 200;
const HISTORY: usize = WINDOW + MAX_LAG + 1;
const HOP: usize = 60; // 5 ms

const TAPS: usize = 33;
/// Karşılaştırma eşiği: en yüksek tepenin bu oranını geçen ilk tepe seçilir (oktav hatasını önler).
const FIRST_PEAK: f32 = 0.88;
const VOICED_ON: f32 = 0.62;
const VOICED_OFF: f32 = 0.48;
/// Bundan sessiz pencereler (≈ -66 dBFS) perdesiz sayılır.
const MIN_MEAN_SQUARE: f32 = 2.5e-7;

pub(super) struct PitchTracker {
    taps: [f32; TAPS],
    fir: [f32; TAPS],
    fir_pos: usize,
    phase: usize,
    history: [f32; HISTORY],
    since_analysis: usize,
    nsdf: [f32; MAX_LAG + 2],
    period: Option<f32>,
}

impl PitchTracker {
    pub fn new() -> Self {
        // 1,6 kHz pencereli-sinc alçak geçiren: hem örnek seyreltme hem harmonik gürültüsünü azaltma.
        let mut taps = [0.0; TAPS];
        let mid = (TAPS - 1) as f32 / 2.0;
        let cutoff = 1600.0 / SAMPLE_RATE as f32;
        for (i, tap) in taps.iter_mut().enumerate() {
            let t = i as f32 - mid;
            let x = std::f32::consts::TAU * cutoff * t;
            let sinc = if t == 0.0 { 2.0 * cutoff } else { x.sin() / (std::f32::consts::PI * t) };
            let hann = 0.5 - 0.5 * (std::f32::consts::TAU * (i as f32 + 1.0) / (TAPS as f32 + 1.0)).cos();
            *tap = sinc * hann;
        }
        let sum: f32 = taps.iter().sum();
        taps.iter_mut().for_each(|t| *t /= sum);
        PitchTracker {
            taps,
            fir: [0.0; TAPS],
            fir_pos: 0,
            phase: 0,
            history: [0.0; HISTORY],
            since_analysis: 0,
            nsdf: [0.0; MAX_LAG + 2],
            period: None,
        }
    }

    /// Son ölçülen periyot (48 kHz örneği olarak); ses perdesizse `None`.
    pub fn period(&self) -> Option<f32> {
        self.period
    }

    pub fn push(&mut self, x: f32) {
        self.fir[self.fir_pos] = x;
        self.fir_pos = (self.fir_pos + 1) % TAPS;
        self.phase += 1;
        if self.phase < DECIMATION {
            return;
        }
        self.phase = 0;
        let (new, old) = self.fir.split_at(self.fir_pos);
        let y: f32 = old.iter().chain(new).zip(&self.taps).map(|(a, b)| a * b).sum();
        self.history.copy_within(1.., 0);
        self.history[HISTORY - 1] = y;
        self.since_analysis += 1;
        if self.since_analysis == HOP {
            self.since_analysis = 0;
            self.period = self.analyse();
        }
    }

    fn analyse(&mut self) -> Option<f32> {
        // Pencere en yeni örneklerde; geçmişe doğru kaydırılır.
        let recent = &self.history[HISTORY - WINDOW..];
        let energy: f32 = recent.iter().map(|v| v * v).sum();
        if energy < MIN_MEAN_SQUARE * WINDOW as f32 {
            return None;
        }
        for lag in MIN_LAG - 1..=MAX_LAG + 1 {
            let Some(start) = (HISTORY - WINDOW).checked_sub(lag) else {
                self.nsdf[lag] = 0.0;
                continue;
            };
            let past = &self.history[start..start + WINDOW];
            let (mut cross, mut past_energy) = (0.0, 0.0);
            for (a, b) in recent.iter().zip(past) {
                cross += a * b;
                past_energy += b * b;
            }
            self.nsdf[lag] = 2.0 * cross / (energy + past_energy + 1e-12);
        }
        let is_peak = |l: usize| self.nsdf[l] > self.nsdf[l - 1] && self.nsdf[l] >= self.nsdf[l + 1];
        let best = (MIN_LAG..=MAX_LAG).filter(|&l| is_peak(l)).map(|l| self.nsdf[l]).fold(0.0, f32::max);
        let threshold = if self.period.is_some() { VOICED_OFF } else { VOICED_ON };
        if best < threshold {
            return None;
        }
        let lag = (MIN_LAG..=MAX_LAG).find(|&l| is_peak(l) && self.nsdf[l] >= FIRST_PEAK * best)?;
        let offset = parabolic_offset(self.nsdf[lag - 1], self.nsdf[lag], self.nsdf[lag + 1]);
        Some((lag as f32 + offset) * DECIMATION as f32)
    }
}

/// Üç komşu değerden tepe noktasının ortadakine göre kesirli konumu.
pub(super) fn parabolic_offset(left: f32, mid: f32, right: f32) -> f32 {
    let curvature = left - 2.0 * mid + right;
    if curvature.abs() < 1e-12 { 0.0 } else { (0.5 * (left - right) / curvature).clamp(-0.5, 0.5) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{noise, voice};

    fn track(x: &[f32]) -> PitchTracker {
        let mut t = PitchTracker::new();
        x.iter().for_each(|&v| t.push(v));
        t
    }

    #[test]
    fn finds_period_across_the_speaking_range() {
        for hz in [75.0, 100.0, 140.0, 220.0, 330.0, 480.0] {
            let period = track(&voice(hz, 0.3)).period().unwrap_or_else(|| panic!("{hz} Hz bulunamadı"));
            let found = SAMPLE_RATE as f32 / period;
            assert!((found / hz - 1.0).abs() < 0.01, "{hz} Hz yerine {found}");
        }
    }

    #[test]
    fn silence_and_noise_are_unvoiced() {
        assert_eq!(track(&vec![0.0; SAMPLE_RATE / 4]).period(), None);
        assert_eq!(track(&noise(0.3, 0.25)).period(), None);
    }
}
