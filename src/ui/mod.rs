//! The TintForge window.

mod app;
mod cards;
mod pages;
pub mod preview;
mod theme;
mod widgets;

pub use app::{App, Options, Page};
use eframe::egui;

pub const ICON_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon-256.png"));

pub fn window_icon() -> egui::IconData {
    match image::load_from_memory(ICON_PNG) {
        Ok(img) => {
            let rgba = img.into_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData { rgba: rgba.into_raw(), width, height }
        }
        Err(_) => egui::IconData::default(),
    }
}

pub(crate) fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("tintforge-logo");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    let img = image::load_from_memory(ICON_PNG).map(|i| i.into_rgba8()).unwrap_or_default();
    let (w, h) = img.dimensions();
    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    let t = ctx.load_texture("tintforge-logo", ci, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

pub fn run(options: Options) -> Result<(), String> {
    let title = if options.demo { "TintForge (demo)" } else if options.sandbox_root.is_some() { "TintForge (sandbox)" } else { "TintForge" };
    let mut viewport = egui::ViewportBuilder::default().with_title(title).with_inner_size([1440.0, 880.0]).with_min_inner_size([1080.0, 620.0]).with_icon(window_icon());
    if options.screenshot.is_some() {
        // Fully on screen: parts of a window outside the screen are not rendered, so
        // PrintWindow would get blank areas there.
        viewport = viewport.with_position([0.0, 0.0]);
    }
    let native = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, persist_window: false, ..Default::default() };
    eframe::run_native(title, native, Box::new(move |cc| Ok(Box::new(app::App::new(cc, options)?)))).map_err(|e| e.to_string())
}
