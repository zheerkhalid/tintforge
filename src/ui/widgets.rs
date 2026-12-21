//! Small shared widgets in the Forge family style.

use super::theme::{pal, semibold, Icon};
use eframe::egui::{self, vec2, Align, Color32, CornerRadius, Frame, Layout, Margin, Response, RichText, Stroke, Ui};

pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    Frame::new().fill(p.card).stroke(Stroke::new(1.0_f32, p.border)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
}

pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let p = pal(ui);
    ui.add_enabled(enabled, egui::Button::new(RichText::new(text).color(p.on_accent).font(semibold(14.0))).fill(p.accent).corner_radius(8))
}

pub fn button(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(text).corner_radius(8))
}

pub fn button_enabled(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    ui.add_enabled(enabled, egui::Button::new(text).corner_radius(8))
}

pub fn chip(ui: &mut Ui, label: &str, active: bool, color: Option<Color32>) -> Response {
    let p = pal(ui);
    let fill = if active { p.selected } else { p.hover };
    let stroke = if active { Stroke::new(1.0_f32, p.accent) } else { Stroke::NONE };
    let mut text = RichText::new(label).size(12.5);
    if let Some(c) = color {
        text = text.color(c);
    }
    ui.add(egui::Button::new(text).fill(fill).stroke(stroke).corner_radius(20).min_size(vec2(0.0, 24.0)))
}

pub fn tag(ui: &mut Ui, label: &str) {
    let p = pal(ui);
    Frame::new().fill(p.hover).corner_radius(10).inner_margin(Margin::symmetric(7, 1)).show(ui, |ui| {
        ui.label(RichText::new(label).size(11.5).color(p.muted));
    });
}

pub fn section(ui: &mut Ui, title: &str) {
    let p = pal(ui);
    ui.add_space(4.0);
    ui.label(RichText::new(title.to_uppercase()).font(semibold(11.5)).color(p.faint));
}

pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str, actions: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(semibold(24.0)));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).color(p.muted));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
    ui.add_space(8.0);
}

pub fn setting_row(ui: &mut Ui, title: &str, text: &str, control: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 280.0).max(200.0));
            ui.label(RichText::new(title).font(semibold(14.0)));
            if !text.is_empty() {
                ui.label(RichText::new(text).size(12.5).color(p.muted));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(6.0);
}

pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, text: &str) {
    let p = pal(ui);
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        if !icon.glyph().is_empty() {
            ui.label(RichText::new(icon.glyph()).size(40.0).color(p.accent));
        }
        ui.add_space(8.0);
        ui.label(RichText::new(title).font(semibold(18.0)));
        ui.label(RichText::new(text).color(p.muted));
        ui.add_space(12.0);
    });
}

pub fn note(ui: &mut Ui, icon: Icon, color: Color32, text: &str) {
    let p = pal(ui);
    Frame::new().fill(color.gamma_multiply(if p.dark { 0.14 } else { 0.10 })).stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.5))).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            if !icon.glyph().is_empty() {
                ui.label(RichText::new(icon.glyph()).color(color));
            }
            ui.label(RichText::new(text).color(p.text));
        });
    });
}

/// A modal dialog. Returns true when it should close (Esc or click outside).
pub fn modal(ctx: &egui::Context, id: &str, width: f32, add: impl FnOnce(&mut Ui)) -> bool {
    let p = super::theme::pal_ctx(ctx);
    let r = egui::Modal::new(egui::Id::new(id))
        .frame(Frame::new().fill(p.card).stroke(Stroke::new(1.0_f32, p.border)).corner_radius(14).inner_margin(Margin::same(20)))
        .show(ctx, |ui| {
            ui.set_width(width);
            add(ui)
        });
    r.should_close()
}

pub fn modal_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(semibold(19.0)));
    ui.add_space(6.0);
}

pub fn para(ui: &mut Ui, text: &str) {
    let p = pal(ui);
    ui.label(RichText::new(text).color(p.muted));
}

/// Placeholder text in the faint colour (the theme's text colour override would
/// otherwise make it look like a real value).
pub fn hint_text(ui: &Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(pal(ui).faint)
}

pub fn label_row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.add_sized(vec2(130.0, 26.0), egui::Label::new(RichText::new(label).color(p.muted)));
        add(ui);
    });
}

/// A small coloured badge with text.
pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
    let p = pal(ui);
    Frame::new().fill(color.gamma_multiply(if p.dark { 0.18 } else { 0.12 })).stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.6))).corner_radius(10).inner_margin(Margin::symmetric(7, 1)).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(text).size(11.5).color(if super::theme::high_contrast() { p.text } else { color })).wrap_mode(egui::TextWrapMode::Extend));
    });
}

/// Segmented buttons for a few choices. Returns the index clicked, and the
/// index hovered (for live previews).
pub fn segmented(ui: &mut Ui, labels: &[String], selected: Option<usize>, staged: Option<usize>, enabled: bool) -> (Option<usize>, Option<usize>) {
    let p = pal(ui);
    let mut clicked = None;
    let mut hovered = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (i, l) in labels.iter().enumerate() {
            let is_sel = staged.or(selected) == Some(i);
            let mut text = RichText::new(l).size(13.0);
            if is_sel {
                text = text.color(p.on_accent).font(semibold(13.0));
            }
            let fill = if is_sel { p.accent } else { p.hover };
            let stroke = if staged == Some(i) && selected != Some(i) { Stroke::new(2.0_f32, p.warn) } else { Stroke::new(1.0_f32, p.border) };
            let r = ui.add_enabled(enabled, egui::Button::new(text).fill(fill).stroke(stroke).corner_radius(7).min_size(vec2(0.0, 28.0)));
            let r = if selected == Some(i) { r.on_hover_text("This is how it is now") } else { r };
            if r.clicked() {
                clicked = Some(i);
            }
            if r.hovered() {
                hovered = Some(i);
            }
        }
    });
    (clicked, hovered)
}
