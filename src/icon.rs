//! Icone del programma (file PNG in `assets/`, incorporati nell'eseguibile).

const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
const TRAY_PNG: &[u8] = include_bytes!("../assets/tray.png");

fn decode(bytes: &[u8], size: u32) -> Vec<u8> {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("icona PNG non valida")
        .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
        .to_rgba8()
        .into_raw()
}

/// Icona della finestra (barra del titolo e barra delle applicazioni).
pub fn window_icon() -> egui::IconData {
    let size = 256;
    egui::IconData {
        rgba: decode(ICON_PNG, size),
        width: size,
        height: size,
    }
}

/// Icona della tray, RGBA `size`×`size`.
pub fn tray_rgba(size: u32) -> Vec<u8> {
    decode(TRAY_PNG, size)
}
