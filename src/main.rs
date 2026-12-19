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
mod i18n;
mod images;
mod markdown;
mod model;
mod range;
mod sysfonts;
mod ui;
#[cfg(test)]
mod tests;

pub const APP_NAME: &str = "rustdown-edit";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_TITLE: &str = concat!("rustdown-edit v", env!("CARGO_PKG_VERSION"));

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([640.0, 420.0])
            .with_title(APP_TITLE)
            .with_app_id(APP_NAME),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
