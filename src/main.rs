#![windows_subsystem = "windows"]

use eframe::egui::ViewportBuilder;
use ses_degistirici::{platform, settings, ui};

fn main() {
    platform::harden_dll_search();
    // Konsol olmadığından ana iş parçacığındaki bir çökme hiçbir iz bırakmadan pencereyi kapatırdı.
    // Ses iş parçacıklarının panikleri arayüzde gösterilir.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        if std::thread::current().name() == Some("main") {
            platform::error_box(&format!(
                "Program beklenmedik biçimde durdu.\nThe program stopped unexpectedly.\n\n{info}"
            ));
        }
    }));
    let Some(_instance) = platform::SingleInstance::acquire() else {
        platform::focus_window(&ui::WINDOW_TITLES);
        return;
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
    let result = eframe::run_native(
        title,
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, settings_path, platform::recordings_dir())))),
    );
    if let Err(error) = result {
        platform::error_box(&format!(
            "Pencere açılamadı. Ekran kartı sürücünüzü güncelleyin.\n\
             Couldn't open the window. Update your graphics driver.\n\n{error}"
        ));
    }
}
