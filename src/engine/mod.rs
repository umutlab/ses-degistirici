//! Ses motoru: saf DSP, cihaz ve arayüzden bağımsız.

mod pitch;
pub mod presets;
mod processor;
mod shifter;
pub(crate) use shifter::hermite;

pub use processor::VoiceProcessor;

/// Motorun ve tüm ses akışlarının örnekleme hızı. Farklı hızdaki cihazları Windows dönüştürür.
pub const SAMPLE_RATE: usize = 48_000;
