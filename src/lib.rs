//! Ses Değiştirici: `engine` (saf DSP) → `audio` (cihazlar, akışlar, kayıt) → `ui`.
//! Üst katman alttakini kullanır, tersi olmaz.
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod audio;
pub mod engine;
pub mod platform;
pub mod settings;
#[cfg(test)]
mod testing;
pub mod ui;
