//! Testler için sentetik ses ve ölçüm yardımcıları.

use crate::engine::SAMPLE_RATE;
use std::f32::consts::TAU;

const SR: f32 = SAMPLE_RATE as f32;

/// Ünlü benzeri ses: gırtlak darbeleri + 700 / 1800 Hz formant rezonansları, tepe 0,5.
pub fn voice(hz: f32, seconds: f32) -> Vec<f32> {
    let mut y = vec![0.0f32; (seconds * SR) as usize];
    for n in 1.. {
        let f = hz * n as f32;
        if f > 8000.0 {
            break;
        }
        let bump = |centre: f32, width: f32| 1.0 / (1.0 + ((f - centre) / width).powi(2));
        let amp = (bump(700.0, 130.0) + 0.3 * bump(1800.0, 200.0) + 0.03) / (1.0 + f / 2000.0);
        for (i, v) in y.iter_mut().enumerate() {
            *v += amp * ((f64::from(f) * i as f64 / f64::from(SR)).fract() as f32 * TAU).cos();
        }
    }
    let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    y.iter_mut().for_each(|v| *v *= 0.5 / peak);
    y
}

pub fn noise(seconds: f32, amplitude: f32) -> Vec<f32> {
    let mut state = 0x9E37_79B9u32;
    (0..(seconds * SR) as usize)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state as f32 / u32::MAX as f32 * 2.0 - 1.0) * amplitude
        })
        .collect()
}

pub fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// Tek frekansta Hann pencereli genlik.
fn magnitude(x: &[f32], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (f64::from(TAU) * i as f64 / x.len() as f64).cos();
        let phase = f64::from(TAU) * f64::from(hz) * i as f64 / f64::from(SR);
        re += f64::from(*v) * w * phase.cos();
        im += f64::from(*v) * w * phase.sin();
    }
    re.hypot(im) as f32 / x.len() as f32
}

/// Temel frekans: 45–700 Hz arasında (beklentiden bağımsız) otokorelasyonun ilk güçlü tepesi.
pub fn fundamental(x: &[f32]) -> f32 {
    let x = &x[..x.len().min(12_000)];
    let n = x.len() - 1100;
    let corr = |lag: usize| -> f32 {
        let (mut c, mut e) = (0.0, 0.0);
        for i in 0..n {
            c += x[i] * x[i + lag];
            e += x[i] * x[i] + x[i + lag] * x[i + lag];
        }
        2.0 * c / e
    };
    let r: Vec<f32> = (0..1080).map(corr).collect();
    let peaks: Vec<usize> = (69..1066).filter(|&l| r[l] > r[l - 1] && r[l] >= r[l + 1]).collect();
    let best = peaks.iter().map(|&l| r[l]).fold(0.0, f32::max);
    let lag = peaks.into_iter().find(|&l| r[l] > 0.9 * best).expect("perde yok");
    SR / lag as f32
}

/// 300–1300 Hz arasındaki formantın ağırlık merkezi (güç zarfından).
pub fn formant_peak(x: &[f32]) -> f32 {
    let x = &x[..x.len().min(16_000)];
    let (mut num, mut den) = (0.0, 0.0);
    let mut f = 300.0;
    while f < 1300.0 {
        let p = magnitude(x, f).powi(2);
        num += f * p;
        den += p;
        f += 6.0;
    }
    num / den
}
