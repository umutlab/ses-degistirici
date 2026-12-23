//! Ses modları ve her modun perde / formant ayarları.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Mode {
    Man,
    Deep,
    Thin,
    Girl,
    Off,
}

impl Mode {
    /// Ekrandaki sıra (en kalından en inceye); kısayollar 1–5.
    pub const ALL: [Mode; 5] = [Mode::Man, Mode::Deep, Mode::Thin, Mode::Girl, Mode::Off];

    /// Yoğunluk %100 iken (yarım ses, formant oranı).
    const fn full_strength(self) -> VoiceParams {
        let (semitones, formant) = match self {
            Mode::Man => (-8.0, 0.80),
            Mode::Deep => (-5.0, 0.85),
            Mode::Thin => (4.0, 1.08),
            Mode::Girl => (6.0, 1.20),
            Mode::Off => (0.0, 1.0),
        };
        VoiceParams { semitones, formant }
    }

    /// Modun ayarlarını yoğunluğa göre (0→1 doğrusal) ölçekler.
    pub fn params(self, intensity: f32) -> VoiceParams {
        let k = if intensity.is_finite() { intensity.clamp(0.0, 1.0) } else { 0.0 };
        let full = self.full_strength();
        VoiceParams { semitones: full.semitones * k, formant: 1.0 + (full.formant - 1.0) * k }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceParams {
    pub semitones: f32,
    pub formant: f32,
}

impl VoiceParams {
    pub const IDENTITY: VoiceParams = VoiceParams { semitones: 0.0, formant: 1.0 };

    pub fn is_identity(self) -> bool {
        self.semitones.abs() < 1e-3 && (self.formant - 1.0).abs() < 1e-3
    }

    pub fn pitch_ratio(self) -> f32 {
        (self.semitones / 12.0).exp2()
    }

    /// İki değeri tek atomik sözcükte taşımak için (ses iş parçacığı yarım güncelleme görmesin).
    pub fn to_bits(self) -> u64 {
        (u64::from(self.semitones.to_bits()) << 32) | u64::from(self.formant.to_bits())
    }

    pub fn from_bits(bits: u64) -> Self {
        VoiceParams { semitones: f32::from_bits((bits >> 32) as u32), formant: f32::from_bits(bits as u32) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_and_zero_intensity_are_identity() {
        assert!(Mode::Off.params(1.0).is_identity());
        assert!(Mode::Girl.params(0.0).is_identity());
        assert!(Mode::Girl.params(f32::NAN).is_identity());
    }

    #[test]
    fn intensity_is_linear_and_clamped() {
        let half = Mode::Girl.params(0.5);
        assert!((half.semitones - 3.0).abs() < 1e-6 && (half.formant - 1.1).abs() < 1e-6);
        assert_eq!(Mode::Deep.params(9.0), Mode::Deep.params(1.0));
        assert_eq!(Mode::Deep.params(-1.0), VoiceParams::IDENTITY);
    }

    #[test]
    fn man_is_deeper_than_deep_at_every_intensity() {
        for k in [0.3, 0.7, 1.0] {
            let (man, deep) = (Mode::Man.params(k), Mode::Deep.params(k));
            assert!(man.semitones < deep.semitones && man.formant < deep.formant);
        }
    }

    #[test]
    fn params_survive_bit_packing() {
        let p = Mode::Man.params(0.73);
        assert_eq!(VoiceParams::from_bits(p.to_bits()), p);
    }
}
