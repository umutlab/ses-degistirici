//! Gerçek donanım denemesi: cihazları listeler, 5 sn canlı oturum çalıştırır, ölçümleri yazar.
//!
//!     cargo run --release --example smoke            # yalnızca sanal kabloya (varsa) gönderir
//!     cargo run --release --example smoke -- --hoparlor   # sesi varsayılan hoparlöre de verir (kulaklık takın)

use std::time::Duration;

use ses_degistirici::audio::devices::{DeviceList, DeviceWatcher};
use ses_degistirici::audio::recorder::Recorder;
use ses_degistirici::audio::session::{LiveSession, Route};
use ses_degistirici::engine::presets::Mode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let to_speaker = std::env::args().any(|a| a == "--hoparlor");
    let watcher = DeviceWatcher::spawn(|| {});
    let list: DeviceList = loop {
        if let Some(result) = watcher.take_update() {
            break result?;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    println!("{list:#?}");
    let microphone = list.microphones.first().ok_or("mikrofon yok")?.clone();
    let speaker = if to_speaker { list.speakers().next().cloned() } else { None };
    let route = Route { microphone, output: list.cable().cloned().or_else(|| speaker.clone()), monitor: speaker };
    let mut recorder = Recorder::new(std::env::temp_dir().join("ses-degistirici-deneme"));
    let session = LiveSession::start(route, Mode::Girl.params(1.0), recorder.tap());
    recorder.start().map_err(|e| format!("{e:?}"))?;
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(500));
        println!("{:?} {:?} kulaklık hatası: {:?}", session.status(), session.meters(), session.take_monitor_error());
    }
    drop(session);
    let recording = recorder.stop().ok_or("kayıt yok")?.map_err(|e| format!("{e:?}"))?;
    let seconds = hound::WavReader::open(&recording.path)?.duration() as f32 / 48_000.0;
    println!("kayıt {seconds:.2} sn, düşen örnek {}", recording.dropped);
    std::fs::remove_file(recording.path)?;
    Ok(())
}
