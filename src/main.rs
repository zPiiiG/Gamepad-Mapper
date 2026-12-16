// In release niente finestra della console su Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod hid;
mod icon;
mod inject;
mod input;
mod pad_model;
mod tray;

fn main() -> eframe::Result {
    let cfg = config::load();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Gamepad Mapper")
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([820.0, 520.0])
            .with_icon(std::sync::Arc::new(icon::window_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "Gamepad Mapper",
        options,
        Box::new(|cc| Ok(Box::new(app::MapperApp::new(cc, cfg)))),
    )
}
