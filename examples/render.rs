//! Bir WAV dosyasını tüm modlardan geçirip yan yana dosyalar üretir (dinleyerek karşılaştırmak için).
//!
//!     cargo run --release --example render -- konusma.wav cikti-klasoru
//!
//! Girdi 48 kHz olmalıdır; çok kanallı dosyanın ilk kanalı kullanılır.

use std::path::Path;

use ses_degistirici::engine::presets::Mode;
use ses_degistirici::engine::{SAMPLE_RATE, VoiceProcessor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, folder] = args.as_slice() else {
        return Err("kullanım: render <girdi.wav> <çıktı klasörü>".into());
    };
    let mut wav = hound::WavReader::open(input)?;
    let spec = wav.spec();
    if spec.sample_rate as usize != SAMPLE_RATE {
        return Err(format!("girdi 48 kHz olmalı, {} Hz geldi", spec.sample_rate).into());
    }
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => wav.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1i64 << (spec.bits_per_sample - 1)) as f32;
            wav.samples::<i32>().map(|s| s.map(|v| v as f32 * scale)).collect::<Result<_, _>>()?
        }
    };
    let mono: Vec<f32> = samples.iter().step_by(spec.channels.into()).copied().collect();
    std::fs::create_dir_all(folder)?;
    for mode in Mode::ALL {
        let mut processor = VoiceProcessor::new(mode.params(1.0));
        let mut audio = mono.clone();
        let start = std::time::Instant::now();
        audio.chunks_mut(480).for_each(|block| processor.process(block));
        let speed = mono.len() as f32 / SAMPLE_RATE as f32 / start.elapsed().as_secs_f32();
        let path = Path::new(folder).join(format!("{mode:?}.wav").to_lowercase());
        let out =
            hound::WavSpec { channels: 1, bits_per_sample: 32, sample_format: hound::SampleFormat::Float, ..spec };
        let mut writer = hound::WavWriter::create(&path, out)?;
        audio.iter().try_for_each(|&v| writer.write_sample(v))?;
        writer.finalize()?;
        println!("{} — gerçek zamanın {speed:.0} katı hızda", path.display());
    }
    Ok(())
}
