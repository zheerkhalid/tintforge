//! Colours, fonts and icon glyphs (light, dark and High Contrast).

use crate::prefs::ThemeChoice;
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference, Visuals};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const TEAL: Color32 = Color32::from_rgb(0x2d, 0xd4, 0xbf);
pub const CORAL: Color32 = Color32::from_rgb(0xff, 0x5a, 0x4e);
pub const AMBER: Color32 = Color32::from_rgb(0xf2, 0xa9, 0x3b);
pub const GREEN: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub rail: Color32,
    pub card: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub warn: Color32,
    pub ok: Color32,
    pub info: Color32,
}

static HIGH_CONTRAST: AtomicBool = AtomicBool::new(false);

/// Windows High Contrast: black, white, yellow and cyan, nothing in between.
pub fn set_high_contrast(on: bool) {
    HIGH_CONTRAST.store(on, Ordering::Relaxed);
}

pub fn high_contrast() -> bool {
    HIGH_CONTRAST.load(Ordering::Relaxed)
}

pub fn palette(dark: bool) -> Palette {
    if high_contrast() {
        return Palette {
            dark: true,
            bg: Color32::BLACK,
            rail: Color32::BLACK,
            card: Color32::BLACK,
            hover: Color32::from_rgb(0x1a, 0x1a, 0x1a),
            selected: Color32::from_rgb(0x00, 0x00, 0x80),
            border: Color32::WHITE,
            text: Color32::WHITE,
            muted: Color32::WHITE,
            faint: Color32::from_rgb(0xc0, 0xc0, 0xc0),
            accent: Color32::from_rgb(0xff, 0xff, 0x00),
            on_accent: Color32::BLACK,
            danger: Color32::from_rgb(0xff, 0x80, 0x80),
            warn: Color32::from_rgb(0xff, 0xff, 0x00),
            ok: Color32::from_rgb(0x3f, 0xf2, 0x3f),
            info: Color32::from_rgb(0x00, 0xff, 0xff),
        };
    }
    if dark {
        Palette {
            dark,
            bg: Color32::from_rgb(0x10, 0x12, 0x1a),
            rail: Color32::from_rgb(0x0b, 0x0c, 0x13),
            card: Color32::from_rgb(0x17, 0x1a, 0x25),
            hover: Color32::from_rgb(0x1e, 0x22, 0x30),
            selected: Color32::from_rgb(0x13, 0x33, 0x36),
            border: Color32::from_rgb(0x2a, 0x2e, 0x3d),
            text: Color32::from_rgb(0xe8, 0xea, 0xf2),
            muted: Color32::from_rgb(0x9b, 0xa1, 0xb5),
            faint: Color32::from_rgb(0x66, 0x6c, 0x80),
            accent: TEAL,
            on_accent: Color32::from_rgb(0x04, 0x1f, 0x1c),
            danger: CORAL,
            warn: AMBER,
            ok: GREEN,
            info: Color32::from_rgb(0x38, 0xbd, 0xf8),
        }
    } else {
        Palette {
            dark,
            bg: Color32::from_rgb(0xf4, 0xf5, 0xf9),
            rail: Color32::from_rgb(0xff, 0xff, 0xff),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
            hover: Color32::from_rgb(0xed, 0xee, 0xf5),
            selected: Color32::from_rgb(0xd5, 0xf5, 0xf0),
            border: Color32::from_rgb(0xdb, 0xdd, 0xe8),
            text: Color32::from_rgb(0x16, 0x18, 0x24),
            muted: Color32::from_rgb(0x58, 0x5d, 0x72),
            faint: Color32::from_rgb(0x8e, 0x93, 0xa6),
            accent: Color32::from_rgb(0x0d, 0x80, 0x76),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xdc, 0x35, 0x2a),
            warn: Color32::from_rgb(0xb4, 0x6c, 0x06),
            ok: Color32::from_rgb(0x16, 0x8a, 0x44),
            info: Color32::from_rgb(0x07, 0x7f, 0xc0),
        }
    }
}

pub fn pal(ui: &egui::Ui) -> Palette {
    palette(ui.visuals().dark_mode)
}

pub fn pal_ctx(ctx: &egui::Context) -> Palette {
    palette(ctx.style().visuals.dark_mode)
}

fn visuals(dark: bool) -> Visuals {
    let p = palette(dark);
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.extreme_bg_color = if dark { Color32::from_rgb(0x0b, 0x0d, 0x14) } else { Color32::WHITE };
    v.faint_bg_color = p.hover;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.faint);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = if dark { Color32::from_rgb(0x15, 0x5e, 0x57) } else { Color32::from_rgb(0xbf, 0xef, 0xe8) };
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.danger;
    let r = CornerRadius::same(6);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.muted);
    v.widgets.inactive.bg_fill = p.hover;
    v.widgets.inactive.weak_bg_fill = p.hover;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border.lerp_to_gamma(p.faint, 0.45));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.hovered.bg_fill = p.border;
    v.widgets.hovered.weak_bg_fill = p.border;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.faint);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.active.bg_fill = p.border;
    v.widgets.active.weak_bg_fill = p.border;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.open.bg_fill = p.hover;
    v.widgets.open.weak_bg_fill = p.hover;
    v
}

static ICON_FONT: AtomicBool = AtomicBool::new(false);

fn fonts_dir() -> std::path::PathBuf {
    std::env::var_os("SystemRoot").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts")
}

fn load_fonts(ctx: &egui::Context) {
    let dir = fonts_dir();
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, files: &[&str]| -> bool {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    // System fonts are read at run time, so the program stays small.
    let regular = add("ui", &["segoeui.ttf"]);
    let semibold = add("ui-semibold", &["seguisb.ttf"]);
    let light = add("ui-light", &["segoeuil.ttf", "segoeui.ttf"]);
    let icons = add("ui-icons", &["segmdl2.ttf", "SegoeIcons.ttf"]);
    let symbols = add("symbols", &["seguisym.ttf"]);
    let cascadia = add("Cascadia Mono", &["CascadiaMono.ttf", "CascadiaCode.ttf", "consola.ttf"]);
    ICON_FONT.store(icons, Ordering::Relaxed);

    let defaults = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut body = Vec::new();
    if regular {
        body.push("ui".to_string());
    }
    if icons {
        body.push("ui-icons".to_string());
    }
    body.extend(defaults.iter().cloned());
    if symbols {
        body.push("symbols".into());
    }
    let mut strong = Vec::new();
    if semibold {
        strong.push("ui-semibold".to_string());
    }
    strong.extend(body.iter().cloned());
    let mut thin = Vec::new();
    if light {
        thin.push("ui-light".to_string());
    }
    thin.extend(body.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, body);
    fonts.families.insert(FontFamily::Name("semibold".into()), strong);
    fonts.families.insert(FontFamily::Name("light".into()), thin);
    let mut mono = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    if cascadia {
        mono.insert(0, "Cascadia Mono".into());
    }
    fonts.families.insert(FontFamily::Monospace, mono);
    ctx.set_fonts(fonts);
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn install(ctx: &egui::Context) {
    load_fonts(ctx);
    ctx.set_visuals_of(Theme::Dark, visuals(true));
    ctx.set_visuals_of(Theme::Light, visuals(false));
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, semibold(22.0)),
            (TextStyle::Body, regular(14.0)),
            (TextStyle::Button, regular(14.0)),
            (TextStyle::Small, regular(12.0)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.scroll.bar_width = 10.0;
        style.spacing.scroll.floating = true;
        style.interaction.selectable_labels = false;
        style.visuals.indent_has_left_vline = false;
    });
}

pub fn apply_choice(ctx: &egui::Context, choice: ThemeChoice) {
    if high_contrast() {
        ctx.set_theme(ThemePreference::Dark);
        return;
    }
    ctx.set_theme(match choice {
        ThemeChoice::Dark => ThemePreference::Dark,
        ThemeChoice::Light => ThemePreference::Light,
        ThemeChoice::System => ThemePreference::System,
    });
}

/// Icon glyphs from the Windows icon font (Segoe MDL2 Assets / Segoe Fluent Icons).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Icon(pub &'static str);

#[allow(dead_code)]
impl Icon {
    pub const SEARCH: Icon = Icon("\u{E721}");
    pub const SETTINGS: Icon = Icon("\u{E713}");
    pub const DELETE: Icon = Icon("\u{E74D}");
    pub const REFRESH: Icon = Icon("\u{E72C}");
    pub const FOLDER: Icon = Icon("\u{E8B7}");
    pub const HISTORY: Icon = Icon("\u{E81C}");
    pub const WARNING: Icon = Icon("\u{E7BA}");
    pub const INFO: Icon = Icon("\u{E946}");
    pub const SHIELD: Icon = Icon("\u{EA18}");
    pub const CHECK: Icon = Icon("\u{E73E}");
    pub const CLOSE: Icon = Icon("\u{E711}");
    pub const CHEVRON_RIGHT: Icon = Icon("\u{E76C}");
    pub const CHEVRON_DOWN: Icon = Icon("\u{E70D}");
    pub const DOCUMENT: Icon = Icon("\u{E8A5}");
    pub const LINK: Icon = Icon("\u{E71B}");
    pub const GLOBE: Icon = Icon("\u{E774}");
    pub const COPY: Icon = Icon("\u{E8C8}");
    pub const PLAY: Icon = Icon("\u{E768}");
    pub const STOP: Icon = Icon("\u{E71A}");
    pub const ADD: Icon = Icon("\u{E710}");
    pub const EDIT: Icon = Icon("\u{E70F}");
    pub const SAVE: Icon = Icon("\u{E74E}");
    pub const LOCK: Icon = Icon("\u{E72E}");
    pub const UNLOCK: Icon = Icon("\u{E785}");
    pub const MORE: Icon = Icon("\u{E712}");
    pub const IMPORT: Icon = Icon("\u{E8B5}");
    pub const EXPORT: Icon = Icon("\u{EDE1}");
    pub const TAG: Icon = Icon("\u{E8EC}");
    pub const SERVER: Icon = Icon("\u{E839}");
    pub const UPLOAD: Icon = Icon("\u{E898}");
    pub const DOWNLOAD: Icon = Icon("\u{E896}");
    pub const CODE: Icon = Icon("\u{E943}");
    pub const TERMINAL: Icon = Icon("\u{E756}");
    pub const KEY: Icon = Icon("\u{E8D7}");
    pub const UP: Icon = Icon("\u{E74A}");
    pub const NEW_FOLDER: Icon = Icon("\u{E8F4}");
    pub const RENAME: Icon = Icon("\u{E8AC}");
    pub const SPLIT: Icon = Icon("\u{E8A9}");
    pub const SWITCH: Icon = Icon("\u{E8AB}");
    pub const PLUG: Icon = Icon("\u{E703}");
    pub const EYE: Icon = Icon("\u{E7B3}");
    pub const HIDE: Icon = Icon("\u{ED1A}");
    pub const SIDEBAR: Icon = Icon("\u{E8A0}");
    pub const NETWORK: Icon = Icon("\u{E968}");
    pub const RESTART: Icon = Icon("\u{E777}");
    pub const LIST: Icon = Icon("\u{EA37}");
    pub const FINGERPRINT: Icon = Icon("\u{E928}");
    pub const COLOR: Icon = Icon("\u{E790}");
    pub const TASKBAR: Icon = Icon("\u{E7C4}");
    pub const START: Icon = Icon("\u{E8FC}");
    pub const EXPLORER: Icon = Icon("\u{EC50}");
    pub const DESKTOP: Icon = Icon("\u{E7F4}");
    pub const MOUSE: Icon = Icon("\u{E962}");
    pub const EFFECTS: Icon = Icon("\u{E8D2}");
    pub const LOCKSCREEN: Icon = Icon("\u{EE3F}");
    pub const UNDO: Icon = Icon("\u{E7A7}");
    pub const REVIEW: Icon = Icon("\u{E9D5}");
    pub const PROFILE: Icon = Icon("\u{E77B}");
    pub const PICTURE: Icon = Icon("\u{EB9F}");
    pub const CLOCK: Icon = Icon("\u{E823}");

    pub fn glyph(self) -> &'static str {
        if ICON_FONT.load(Ordering::Relaxed) {
            self.0
        } else {
            ""
        }
    }

    pub fn with(self, text: &str) -> String {
        if ICON_FONT.load(Ordering::Relaxed) {
            format!("{}  {text}", self.0)
        } else {
            text.to_string()
        }
    }
}

