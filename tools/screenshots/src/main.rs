//! `cargo run -p screenshots` → docs/screenshots/*.png

use std::path::Path;

use egui_kittest::Harness;
use ses_degistirici::audio::devices::{Device, DeviceList};
use ses_degistirici::audio::session::Meters;
use ses_degistirici::engine::presets::Mode;
use ses_degistirici::settings::{self, Language, Settings};
use ses_degistirici::ui::{App, WINDOW_SIZE};

/// egui_kittest'in çevreye bıraktığı boşluk; görüntüden kırpılır.
const MARGIN: f32 = 8.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ready = Settings { first_run_done: true, ..Settings::default() };
    let talking = |hz| Meters { input_peak: 0.32, output_peak: 0.3, pitch_hz: Some(hz), latency_ms: 41.0 };
    shoot("ana_ekran", &Settings { mode: Mode::Man, ..ready.clone() }, true, None)?;
    shoot("canli_kiz_sesi", &Settings { intensity: 1.0, ..ready.clone() }, true, Some(talking(128.0)))?;
    shoot("kablo_yok", &Settings { monitor_on: true, ..ready.clone() }, false, None)?;
    let english = Settings { language: Language::En, mode: Mode::Deep, ..ready };
    shoot("english", &english, true, Some(talking(182.0)))?;
    shoot("kurulum_rehberi", &Settings::default(), false, None)
}

fn shoot(name: &str, settings: &Settings, cable: bool, live: Option<Meters>) -> Result<(), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let path = folder.path().join("settings.json");
    settings::save(&path, settings)?;
    let device = |name: &str| Device { id: name.into(), name: name.into() };
    let mut outputs = vec![device("Hoparlör (Realtek High Definition Audio)")];
    if cable {
        outputs.push(device("CABLE Input (VB-Audio Virtual Cable)"));
    }
    let devices = DeviceList { microphones: vec![device("Mikrofon (USB Kulaklık)")], outputs };
    let mut harness = Harness::builder()
        .with_size([WINDOW_SIZE[0] + 2.0 * MARGIN, WINDOW_SIZE[1] + 2.0 * MARGIN])
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut Option<App>| {
                app.get_or_insert_with(|| App::demo(ui.ctx(), path.clone(), devices.clone(), live)).contents(ui);
            },
            None,
        );
    harness.run_steps(10);
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots").join(format!("{name}.png"));
    let edge = (MARGIN * 2.0) as u32;
    let image = harness.render()?;
    let (width, height) = (image.width() - 2 * edge, image.height() - 2 * edge);
    image::imageops::crop_imm(&image, edge, edge, width, height).to_image().save(&file)?;
    println!("{}", file.display());
    Ok(())
}
