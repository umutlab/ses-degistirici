//! Perde-eşzamanlı kaydırıcı (Lent / TD-PSOLA).
//!
//! Sesin her titreşim periyodunun çevresinden iki periyotluk bir "tane" alınır ve yeni perdenin
//! aralığıyla yeniden dizilir. Taneler formant oranıyla hızlı/yavaş okunduğu için ses rengi perdeden
//! bağımsız değişir. FFT penceresi beklenmez: gecikme konuşanın kendi periyoduna bağlıdır
//! (100 Hz'de ≈ 25 ms, 200 Hz'de ≈ 12 ms).

use super::SAMPLE_RATE;
use super::pitch::{PitchTracker, parabolic_offset};
use super::presets::VoiceParams;

const LEN: usize = 8192; // en uzun tane (65 Hz, formant 0,8) için fazlasıyla yeterli
const MASK: u64 = LEN as u64 - 1;
/// Perdesiz sesler (s, ş, f, nefes) için sabit tane yarı genişliği: 5 ms.
const UNVOICED_HALF: f32 = 240.0;
const LAG_SEARCH: f32 = 0.12;

struct Ring([f32; LEN]);

impl Ring {
    fn at(&self, i: i64) -> f32 {
        self.0[(i as u64 & MASK) as usize]
    }

    /// Kesirli konumda 4 noktalı Hermite okuma.
    fn read(&self, pos: f64) -> f32 {
        let base = pos.floor();
        let i = base as i64;
        hermite([self.at(i - 1), self.at(i), self.at(i + 1), self.at(i + 2)], (pos - base) as f32)
    }
}

pub(crate) fn hermite([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    let c1 = 0.5 * (c - a);
    let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let c3 = 0.5 * (d - a) + 1.5 * (b - c);
    ((c3 * t + c2) * t + c1) * t + b
}

pub(super) struct Shifter {
    input: Box<Ring>,
    output: Box<Ring>,
    tracker: PitchTracker,
    /// Şimdiye dek yazılan giriş örneği sayısı; çıkış zamanı da budur.
    now: i64,
    /// En yeni periyot işareti (giriş zamanı).
    mark: Option<f64>,
    /// Son yerleştirilen tanenin merkezi (çıkış zamanı).
    last_centre: f64,
    next_start: f64,
    /// Son perdeli bölümün periyodu; perdesiz bölümlerde gecikmeyi sabit tutmak için.
    held_period: f32,
}

impl Shifter {
    pub fn new() -> Self {
        Shifter {
            input: Box::new(Ring([0.0; LEN])),
            output: Box::new(Ring([0.0; LEN])),
            tracker: PitchTracker::new(),
            now: 0,
            mark: None,
            last_centre: 0.0,
            next_start: 0.0,
            held_period: 320.0,
        }
    }

    pub fn pitch_hz(&self) -> Option<f32> {
        self.tracker.period().map(|p| SAMPLE_RATE as f32 / p)
    }

    /// O anki konuşma perdesinde girişten çıkışa ortalama gecikme (örnek).
    pub fn latency_samples(&self, params: VoiceParams) -> f32 {
        self.held_period * (1.5 + 1.0 / params.formant)
    }

    pub fn process(&mut self, x: f32, params: VoiceParams) -> f32 {
        self.input.0[(self.now as u64 & MASK) as usize] = x;
        self.now += 1;
        self.tracker.push(x);
        match self.tracker.period() {
            Some(period) => {
                self.held_period = period;
                self.advance_marks(period);
            }
            None => self.mark = None,
        }
        if self.now as f64 >= self.next_start {
            self.place_grain(params);
        }
        let slot = &mut self.output.0[(self.now as u64 & MASK) as usize];
        std::mem::take(slot)
    }

    /// Periyot işaretlerini, gelen veri izin verdiği kadar ileri taşır.
    fn advance_marks(&mut self, period: f32) {
        let newest_usable = self.now as f64 - f64::from(period) - 3.0;
        let mut mark = match self.mark {
            // Periyot birden uzadıysa işaretin çevresi henüz gelmemiş olabilir: bir önceki darbeye dön.
            Some(m) if m > newest_usable => (m - f64::from(period)).min(newest_usable),
            Some(m) if m > newest_usable - 3.0 * f64::from(period) => m,
            _ => self.find_onset(period),
        };
        while mark + f64::from(period * (1.0 + LAG_SEARCH)) <= newest_usable {
            mark += self.matching_lag(mark, period);
        }
        self.mark = Some(mark);
    }

    /// Perdeli bölüm başlangıcı: son periyottaki en güçlü tepe (gırtlak darbesi) işaret olur.
    fn find_onset(&self, period: f32) -> f64 {
        let end = self.now - period as i64 - 3;
        (end - period as i64..end)
            .max_by(|&a, &b| self.input.at(a).abs().total_cmp(&self.input.at(b).abs()))
            .unwrap_or(end) as f64
    }

    /// İşaretten bir periyot sonraki en benzer dalga biçimine olan (kesirli) uzaklık.
    fn matching_lag(&self, mark: f64, period: f32) -> f64 {
        let centre = mark.round() as i64;
        let half = (period * 0.5) as i64;
        let lo = (period * (1.0 - LAG_SEARCH)) as i64;
        let hi = (period * (1.0 + LAG_SEARCH)) as i64;
        let score = |lag: i64| {
            let (mut cross, mut energy) = (0.0f32, 1e-9f32);
            for k in -half..=half {
                let (a, b) = (self.input.at(centre + k), self.input.at(centre + lag + k));
                cross += a * b;
                energy += b * b;
            }
            cross / energy.sqrt()
        };
        let (mut best, mut best_score) = (period.round() as i64, f32::MIN);
        for lag in lo..=hi {
            let s = score(lag);
            if s > best_score {
                (best, best_score) = (lag, s);
            }
        }
        if best == lo || best == hi {
            return f64::from(period); // arama aralığında tepe yok: ölçülen periyoda güven
        }
        best as f64 + f64::from(parabolic_offset(score(best - 1), best_score, score(best + 1)))
    }

    fn place_grain(&mut self, params: VoiceParams) {
        let formant = params.formant;
        let (source, half_in, spacing) = match (self.tracker.period(), self.mark) {
            (Some(period), Some(mark)) => (mark, period, period / params.pitch_ratio()),
            _ => {
                let delay = (self.held_period * 1.5).max(UNVOICED_HALF) + 3.0;
                (self.now as f64 - f64::from(delay), UNVOICED_HALF, UNVOICED_HALF / formant)
            }
        };
        let half_out = half_in / formant;
        // Merkezler arası uzaklık yeni perdeyi belirler; periyot büyüdüyse geçmişe yazılamaz.
        let centre = (self.last_centre + f64::from(spacing)).max(self.now as f64 + f64::from(half_out));
        let gain = (spacing / half_out).sqrt();

        let first = (centre - f64::from(half_out)).ceil() as i64;
        let last = (centre + f64::from(half_out)).floor() as i64;
        let step = std::f64::consts::PI / f64::from(half_out);
        for n in first.max(self.now)..=last {
            let k = n as f64 - centre;
            let window = 0.5 + 0.5 * (k * step).cos() as f32;
            let value = self.input.read(source + k * f64::from(formant));
            self.output.0[(n as u64 & MASK) as usize] += value * window * gain;
        }
        self.last_centre = centre;
        self.next_start = centre + f64::from(spacing) - f64::from(half_out);
    }
}
