// Evita la ventana de consola en Windows (en release).
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod autosave;
mod clip;
mod egui_fonts;
mod export;
mod highlight;
mod header_footer;
mod i18n;
mod icons;
mod images;
mod markdown;
mod model;
mod range;
mod sysfonts;
mod ui;
mod update;
#[cfg(test)]
mod tests;

pub const APP_NAME: &str = "rustdown-edit";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_TITLE: &str = concat!("rustdown-edit v", env!("CARGO_PKG_VERSION"));

const ICON_PNG: &[u8] = include_bytes!("../assets/icons/256x256.png");

/// Icono de la ventana (barra de tareas, alt-tab y decoración del sistema).
fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180.0, 820.0])
        .with_min_inner_size([640.0, 420.0])
        .with_title(APP_TITLE)
        .with_app_id(APP_NAME);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
