#![windows_subsystem = "windows"]

use eframe::egui::ViewportBuilder;
use ses_degistirici::{platform, settings, ui};

fn main() -> eframe::Result {
    let Some(_instance) = platform::SingleInstance::acquire() else {
        platform::focus_window(&ui::WINDOW_TITLES);
        return Ok(());
    };
    let settings_path = settings::default_path();
    let title = match settings::load(&settings_path).language {
        settings::Language::Tr => ui::WINDOW_TITLES[0],
        settings::Language::En => ui::WINDOW_TITLES[1],
    };
    let mut viewport = ViewportBuilder::default()
        .with_inner_size(ui::WINDOW_SIZE)
        .with_clamp_size_to_monitor_size(true)
        .with_min_inner_size([400.0, 480.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, settings_path, platform::recordings_dir())))),
    )
}
