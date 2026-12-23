//! İki ayrı ses cihazının saat farkını kapatan tampon okuyucu.
//!
//! Mikrofon ve çıkış "48 kHz" dese de gerçek hızları binde birkaç farklıdır; düz bir tampon dakikalar
//! içinde ya boşalır (çıtırtı) ya dolar (gecikme büyür). Okuyucu tamponun doluluğuna bakıp okuma
//! hızını duyulmayacak kadar (en çok %0,5) değiştirir.

use rtrb::Consumer;

use crate::engine::SAMPLE_RATE;
use crate::engine::hermite;

/// Okumadan sonra tamponda ortalama beklemesi istenen ses: 15 ms (bir paket + 5 ms zamanlama payı).
/// Daha azı, paket okumanın hemen ardına kaydığı anda tamponu boşaltır.
pub(super) const LINK_TARGET: usize = 15 * SAMPLE_RATE / 1000;
const MAX_CORRECTION: f64 = 0.005;
/// Hedefin bu kadar üstüne çıkan birikme (≈ 40 ms) bekletilmez, atılır.
const MAX_EXCESS: usize = SAMPLE_RATE / 25;

pub(super) struct DriftReader {
    source: Consumer<f32>,
    /// Okumadan sonra tamponda kalması istenen örnek sayısı.
    target: usize,
    level: f64,
    points: [f32; 4],
    fraction: f64,
    primed: bool,
    gain: f32,
}

impl DriftReader {
    pub fn new(source: Consumer<f32>, target: usize) -> Self {
        DriftReader { source, target, level: target as f64, points: [0.0; 4], fraction: 0.0, primed: false, gain: 0.0 }
    }

    /// Tamponda ortalama bekleyen örnek sayısı.
    pub fn level(&self) -> usize {
        self.level.max(0.0) as usize
    }

    pub fn fill(&mut self, out: &mut [f32]) {
        let available = self.source.slots();
        if !self.primed {
            if available < self.target + out.len() {
                self.fade_out(out);
                return;
            }
            self.primed = true;
            self.level = self.target as f64;
        }
        let keep = self.target + out.len();
        if available > keep + MAX_EXCESS
            && let Ok(chunk) = self.source.read_chunk(available - keep)
        {
            chunk.commit_all();
            self.gain = 0.0; // atlama noktası yumuşak girsin
        }
        let left_over = self.source.slots() as f64 - out.len() as f64;
        self.level += (left_over - self.level) * 0.02;
        let error = (self.level - self.target as f64) / SAMPLE_RATE as f64;
        let rate = 1.0 + (error * 0.5).clamp(-MAX_CORRECTION, MAX_CORRECTION);

        for i in 0..out.len() {
            while self.fraction >= 1.0 {
                let Ok(next) = self.source.pop() else {
                    self.primed = false; // tampon boşaldı: yeniden dolana dek sessizlik
                    self.fade_out(&mut out[i..]);
                    return;
                };
                self.points = [self.points[1], self.points[2], self.points[3], next];
                self.fraction -= 1.0;
            }
            self.gain = (self.gain + 1.0 / 240.0).min(1.0);
            out[i] = hermite(self.points, self.fraction as f32) * self.gain;
            self.fraction += rate;
        }
    }

    /// Ani kesilme "tık" sesi çıkarır; son değerden sıfıra 5 ms'de iner.
    fn fade_out(&mut self, out: &mut [f32]) {
        for v in out {
            self.gain = (self.gain - 1.0 / 240.0).max(0.0);
            *v = self.points[2] * self.gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rtrb::RingBuffer;

    /// `mic_rate` hızında üreten mikrofonu `seconds` boyunca 48 kHz çıkışla buluşturur.
    fn simulate(mic_rate: f64, seconds: usize) -> (Vec<f32>, usize) {
        let (mut producer, consumer) = RingBuffer::new(SAMPLE_RATE);
        let mut reader = DriftReader::new(consumer, LINK_TARGET);
        let mut out = Vec::new();
        let (mut produced, mut worst) = (0usize, 0);
        for tick in 1..=seconds * 100 {
            let due = (tick as f64 * mic_rate / 100.0) as usize;
            while produced < due {
                let phase = (produced as f64 * 440.0 / mic_rate).fract() * std::f64::consts::TAU;
                producer.push(0.5 * phase.sin() as f32).unwrap();
                produced += 1;
            }
            let mut block = [0.0; 480];
            reader.fill(&mut block);
            out.extend(block);
            if tick > 500 {
                worst = worst.max(reader.source.slots());
            }
        }
        (out, worst)
    }

    #[test]
    fn clock_mismatch_causes_neither_dropouts_nor_growing_delay() {
        for mic_rate in [47_930.0, 48_000.0, 48_070.0] {
            let (out, worst) = simulate(mic_rate, 60);
            assert!(worst < LINK_TARGET + 960, "{mic_rate}: tamponda {worst} örnek birikti");
            let biggest_step = out[4800..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            assert!(biggest_step < 0.032, "{mic_rate}: kopukluk {biggest_step}"); // 440 Hz'in en dik eğimi 0,0288
        }
    }

    /// WASAPI sesi 10 ms'lik paketlerle verir. Saatler kaydıkça paket, okumanın bir öncesine bir sonrasına
    /// düşer; bu kaymalarda (ve zamanlama oynadığında) ses kopmamalı.
    fn dropouts_with_packets(mic_rate: f64, phase: f64) -> usize {
        let (mut producer, consumer) = RingBuffer::new(SAMPLE_RATE);
        let mut reader = DriftReader::new(consumer, LINK_TARGET);
        let mut seed = 1u32;
        let mut jitter = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(seed >> 16) / 65_536.0 * 0.002
        };
        let mut arrival = 0.0;
        let (mut packets, mut dropouts) = (0u32, 0);
        for tick in 1..=60_000 {
            let now = f64::from(tick) * 0.01 + phase + jitter();
            while arrival <= now {
                assert!(producer.push_partial_slice(&[0.5; 480]).1.is_empty());
                packets += 1;
                arrival = f64::from(packets) * 480.0 / mic_rate + jitter();
            }
            let was_primed = reader.primed;
            reader.fill(&mut [0.0; 480]);
            dropouts += usize::from(was_primed && !reader.primed);
        }
        dropouts
    }

    #[test]
    fn packets_drifting_past_the_reader_cause_no_dropouts() {
        for ppm in [-500.0, -100.0, -20.0, 0.0, 20.0, 100.0, 500.0] {
            for phase in [0.0, 0.001, 0.005, 0.0095] {
                let dropouts = dropouts_with_packets(48_000.0 * (1.0 + ppm / 1e6), phase);
                assert_eq!(dropouts, 0, "{ppm} ppm, faz {phase}: 10 dakikada {dropouts} kopma");
            }
        }
    }

    #[test]
    fn backlog_is_dropped_at_once() {
        let (mut producer, consumer) = RingBuffer::new(SAMPLE_RATE);
        let mut reader = DriftReader::new(consumer, LINK_TARGET);
        (0..24_000).for_each(|_| producer.push(0.1).unwrap());
        reader.fill(&mut [0.0; 480]);
        assert!(reader.source.slots() <= LINK_TARGET + 10);
    }

    #[test]
    fn empty_source_gives_silence() {
        let (_producer, consumer) = RingBuffer::new(1000);
        let mut block = [1.0; 480];
        DriftReader::new(consumer, LINK_TARGET).fill(&mut block);
        assert_eq!(block, [0.0; 480]);
    }
}
