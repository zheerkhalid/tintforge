//! Live mock previews: small drawings of the desktop, taskbar, Start,
//! File Explorer, menus, pointers, text and the lock screen, painted from a
//! set of option values. The card shows "Now" and "After" side by side, both
//! drawn by the same code, so the only difference is the option itself.

use crate::model::Scene;
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle};
use std::collections::HashMap;

/// Everything the previews need to know, read from option keys.
#[derive(Clone, Debug)]
pub struct Mock {
    pub win11: bool,
    keys: HashMap<String, String>,
}

impl Mock {
    pub fn new(keys: HashMap<String, String>, build: u32) -> Mock {
        Mock { win11: build >= crate::model::WIN11, keys }
    }

    pub fn with(&self, id: &str, key: &str) -> Mock {
        let mut m = self.clone();
        m.keys.insert(id.to_string(), key.to_string());
        m
    }

    pub fn k(&self, id: &str) -> &str {
        self.keys.get(id).map(String::as_str).unwrap_or("")
    }

    fn on(&self, id: &str, default: bool) -> bool {
        match self.k(id) {
            "on" | "show" | "classic" => true,
            "off" | "hide" | "new" => false,
            _ => default,
        }
    }

    fn apps_dark(&self) -> bool {
        self.k("theme.apps") == "dark"
    }
    fn sys_dark(&self) -> bool {
        match self.k("theme.system") {
            "dark" => true,
            "light" => false,
            _ => !self.win11,
        }
    }
    pub fn accent(&self) -> Color32 {
        crate::accent::parse(self.k("theme.accent")).map(|c| Color32::from_rgb(c[0], c[1], c[2])).unwrap_or(Color32::from_rgb(0x00, 0x78, 0xd4))
    }
    fn transparency(&self) -> bool {
        self.on("theme.transparency", true)
    }
}

/// Pictures for wallpaper and lock screen previews, when the file could be loaded.
#[derive(Default)]
pub struct Pics<'a> {
    pub wallpaper: Option<&'a TextureHandle>,
    pub lock: Option<&'a TextureHandle>,
}

/// A painter in a 320 x 200 design space.
struct D<'a> {
    p: &'a Painter,
    o: Pos2,
    u: f32,
}

impl D<'_> {
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.o + vec2(x * self.u, y * self.u), vec2(w * self.u, h * self.u))
    }
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x * self.u, y * self.u)
    }
    fn fill(&self, x: f32, y: f32, w: f32, h: f32, rad: f32, c: Color32) {
        self.p.rect_filled(self.r(x, y, w, h), CornerRadius::same((rad * self.u).round().clamp(0.0, 255.0) as u8), c);
    }
    fn stroke(&self, x: f32, y: f32, w: f32, h: f32, rad: f32, width: f32, c: Color32) {
        self.p.rect_stroke(self.r(x, y, w, h), CornerRadius::same((rad * self.u).round().clamp(0.0, 255.0) as u8), Stroke::new(width.max(0.5), c), egui::StrokeKind::Inside);
    }
    fn text(&self, x: f32, y: f32, s: &str, size: f32, c: Color32, align: Align2) {
        self.p.text(self.pt(x, y), align, s, FontId::proportional((size * self.u).max(4.0)), c);
    }
    fn circle(&self, x: f32, y: f32, rad: f32, c: Color32) {
        self.p.circle_filled(self.pt(x, y), rad * self.u, c);
    }
    fn ring(&self, x: f32, y: f32, rad: f32, w: f32, c: Color32) {
        self.p.circle_stroke(self.pt(x, y), rad * self.u, Stroke::new(w, c));
    }
    fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Color32) {
        self.p.line_segment([self.pt(x0, y0), self.pt(x1, y1)], Stroke::new(w * self.u.max(0.6), c));
    }
    fn poly(&self, pts: &[(f32, f32)], fill: Color32, stroke: Stroke) {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| self.pt(*x, *y)).collect();
        self.p.add(Shape::convex_polygon(v, fill, stroke));
    }
    fn dashed(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        let r = self.r(x, y, w, h);
        let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
        self.p.extend(Shape::dashed_line(&pts, Stroke::new(1.0_f32, c), 3.0, 2.5));
    }
}

fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0) as u8)
}

/// Two colours for an invented picture: from the file name, so each picture looks different.
fn picture_colours(path: &str) -> (Color32, Color32) {
    if path.is_empty() {
        return (Color32::from_rgb(0x1b, 0x4f, 0xa8), Color32::from_rgb(0x8e, 0xc5, 0xff));
    }
    const SETS: [(u32, u32); 6] = [(0x0f2a4a, 0xf2a65a), (0x123d2b, 0x9fd8a4), (0x2b1450, 0xf08fc0), (0x0b3b4f, 0x7fe0d4), (0x3a1f0f, 0xf5c26b), (0x1d2340, 0x9aa7ff)];
    let (a, b) = SETS[(hash(path) % SETS.len() as u32) as usize];
    let c = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    (c(a), c(b))
}

fn gradient(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), mix(top, bottom, 0.35));
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), mix(top, bottom, 0.7));
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

/// A picture (texture or invented) filling `r`, placed the way `fit` says.
fn picture(p: &Painter, r: Rect, tex: Option<&TextureHandle>, path: &str, fit: &str) {
    let (a, b) = picture_colours(path);
    match tex {
        None => {
            gradient(p, r, a, b);
            // A soft "bloom" so it reads as a picture.
            let c = r.center() + vec2(r.width() * 0.12, r.height() * 0.05);
            for i in 0..4 {
                p.circle_filled(c, r.height() * (0.42 - i as f32 * 0.09), alpha(mix(b, Color32::WHITE, 0.3), 0.10 + i as f32 * 0.05));
            }
        }
        Some(t) => {
            let ts = t.size_vec2();
            let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let aspect = ts.x / ts.y.max(1.0);
            let ra = r.width() / r.height().max(1.0);
            match fit {
                "fit" => {
                    p.rect_filled(r, 0.0, Color32::BLACK);
                    let size = if aspect > ra { vec2(r.width(), r.width() / aspect) } else { vec2(r.height() * aspect, r.height()) };
                    p.image(t.id(), Rect::from_center_size(r.center(), size), full, Color32::WHITE);
                }
                "stretch" => {
                    p.image(t.id(), r, full, Color32::WHITE);
                }
                "center" | "tile" => {
                    p.rect_filled(r, 0.0, Color32::BLACK);
                    let size = vec2(r.width() * 0.45, r.width() * 0.45 / aspect);
                    if fit == "center" {
                        p.image(t.id(), Rect::from_center_size(r.center(), size), full, Color32::WHITE);
                    } else {
                        let clip = p.with_clip_rect(r);
                        let mut y = r.top();
                        while y < r.bottom() {
                            let mut x = r.left();
                            while x < r.right() {
                                clip.image(t.id(), Rect::from_min_size(pos2(x, y), size), full, Color32::WHITE);
                                x += size.x;
                            }
                            y += size.y.max(4.0);
                        }
                    }
                }
                _ => {
                    // Fill (and span): crop to the area's shape.
                    let uv = if aspect > ra {
                        let w = ra / aspect;
                        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
                    } else {
                        let h = aspect / ra;
                        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
                    };
                    p.image(t.id(), r, uv, Color32::WHITE);
                }
            }
        }
    }
    if tex.is_none() && matches!(fit, "fit" | "center" | "tile") {
        // Show the position with an invented picture too.
        let frame = match fit {
            "fit" => Some(Rect::from_center_size(r.center(), vec2(r.width(), r.width() * 0.5))),
            "center" => Some(Rect::from_center_size(r.center(), vec2(r.width() * 0.45, r.height() * 0.45))),
            _ => None,
        };
        let back = Color32::from_rgb(0x10, 0x10, 0x10);
        if let Some(f) = frame {
            let f = f.intersect(r);
            p.rect_filled(Rect::from_min_max(r.min, pos2(r.max.x, f.min.y)), 0.0, back);
            p.rect_filled(Rect::from_min_max(pos2(r.min.x, f.max.y), r.max), 0.0, back);
            p.rect_filled(Rect::from_min_max(pos2(r.min.x, f.min.y), pos2(f.min.x, f.max.y)), 0.0, back);
            p.rect_filled(Rect::from_min_max(pos2(f.max.x, f.min.y), pos2(r.max.x, f.max.y)), 0.0, back);
        } else {
            let (cols, rows) = (4, 3);
            for i in 1..cols {
                let x = r.left() + r.width() * i as f32 / cols as f32;
                p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(1.0_f32, alpha(Color32::BLACK, 0.5)));
            }
            for j in 1..rows {
                let y = r.top() + r.height() * j as f32 / rows as f32;
                p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(1.0_f32, alpha(Color32::BLACK, 0.5)));
            }
        }
    }
}

/// Draws a scene into `rect`. `focus` is the option the preview is about.
pub fn draw(painter: &Painter, rect: Rect, scene: Scene, m: &Mock, pics: &Pics, focus: &str) {
    let painter = painter.with_clip_rect(rect);
    let u = (rect.width() / 320.0).min(rect.height() / 200.0);
    let o = rect.center() - vec2(160.0 * u, 100.0 * u);
    let d = D { p: &painter, o, u };
    // Background behind the 320 x 200 design area (letterbox).
    painter.rect_filled(rect, 0.0, Color32::from_rgb(0x20, 0x22, 0x28));
    match scene {
        Scene::Desktop => desktop(&d, m, pics, focus),
        Scene::Window => window_scene(&d, m, pics),
        Scene::Taskbar => taskbar_scene(&d, m, pics, focus),
        Scene::Clock => clock_scene(&d, m, pics),
        Scene::Start => start_scene(&d, m, pics),
        Scene::Explorer => explorer_scene(&d, m, pics, focus),
        Scene::ContextMenu => menu_scene(&d, m, pics, focus),
        Scene::Icons => icons_scene(&d, m, pics, focus),
        Scene::Cursor => cursor_scene(&d, m, focus),
        Scene::Mouse => mouse_scene(&d, m, focus),
        Scene::Wheel => wheel_scene(&d, m, focus),
        Scene::Text => text_scene(&d, m),
        Scene::Animation => animation_scene(&d, m, pics, focus),
        Scene::Lock => lock_scene(&d, m, pics),
        Scene::SignIn => signin_scene(&d, m, pics),
    }
}

fn wallpaper(d: &D, m: &Mock, pics: &Pics) {
    picture(d.p, d.r(0.0, 0.0, 320.0, 200.0), pics.wallpaper, m.k("desktop.wallpaper"), m.k("desktop.wallpaper_fit"));
}

// ---------------------------------------------------------------- colours of Windows parts

struct Surf {
    bg: Color32,
    fg: Color32,
    sub: Color32,
    line: Color32,
}

fn app_colours(dark: bool) -> Surf {
    if dark {
        Surf { bg: Color32::from_rgb(0x20, 0x20, 0x20), fg: Color32::from_rgb(0xf0, 0xf0, 0xf0), sub: Color32::from_rgb(0x2c, 0x2c, 0x2c), line: Color32::from_rgb(0x3a, 0x3a, 0x3a) }
    } else {
        Surf { bg: Color32::from_rgb(0xf9, 0xf9, 0xf9), fg: Color32::from_rgb(0x1a, 0x1a, 0x1a), sub: Color32::from_rgb(0xee, 0xee, 0xee), line: Color32::from_rgb(0xdc, 0xdc, 0xdc) }
    }
}

/// Taskbar and Start colour.
fn shell_bg(m: &Mock) -> Color32 {
    let dark = m.sys_dark();
    let mut c = if dark { Color32::from_rgb(0x1c, 0x1c, 0x1c) } else { Color32::from_rgb(0xee, 0xee, 0xf0) };
    if dark && m.on("theme.accent_taskbar", false) {
        c = mix(m.accent(), Color32::BLACK, 0.45);
    }
    if m.transparency() {
        alpha(c, 0.80)
    } else {
        c
    }
}

fn shell_fg(m: &Mock) -> Color32 {
    if m.sys_dark() {
        Color32::from_rgb(0xf2, 0xf2, 0xf2)
    } else {
        Color32::from_rgb(0x1a, 0x1a, 0x1a)
    }
}

fn app_icon(d: &D, x: f32, y: f32, s: f32, c: Color32) {
    d.fill(x, y, s, s, s * 0.22, c);
}

fn start_logo(d: &D, x: f32, y: f32, s: f32, c: Color32) {
    let g = s * 0.08;
    let h = (s - g) / 2.0;
    for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        d.fill(x + i * (h + g), y + j * (h + g), h, h, 0.4, c);
    }
}

// ---------------------------------------------------------------- taskbar

fn taskbar(d: &D, m: &Mock, y: f32, h_full: f32, focus: &str) {
    let bg = shell_bg(m);
    let fg = shell_fg(m);
    let accent = m.accent();
    if m.on("taskbar.autohide", false) {
        d.fill(0.0, y + h_full - 1.5, 320.0, 1.5, 0.0, bg);
        if focus == "taskbar.autohide" {
            d.dashed(1.0, y, 318.0, h_full - 2.0, alpha(Color32::WHITE, 0.7));
            d.text(160.0, y + h_full / 2.0 - 1.0, "Hidden until you point at the bottom edge", 6.0, Color32::WHITE, Align2::CENTER_CENTER);
        }
        return;
    }
    let small = !m.win11 && m.on("taskbar.smallicons", false);
    let h = if small { h_full * 0.72 } else { h_full };
    let y = y + (h_full - h);
    d.fill(0.0, y, 320.0, h, 0.0, bg);
    d.line(0.0, y, 320.0, y, 0.3, alpha(fg, 0.15));
    let is = h * 0.56;
    let cy = y + (h - is) / 2.0;
    let anim_glow = |x: f32| {
        if m.on("fx.taskbar_anim", true) && focus == "fx.taskbar_anim" {
            d.ring(x + is / 2.0, cy + is / 2.0, is * 0.95, 1.0, alpha(accent, 0.7));
        }
    };

    // Tray and clock on the right; the buttons must stay left of them.
    let seconds = m.on("taskbar.seconds", false);
    let tw = if seconds { is * 2.1 } else { is * 1.45 };
    let rx = 317.0 - tw;
    let dots_left = rx - is * 0.5 - 2.0 * is * 0.42 - is * 0.2;
    // The combine preview leaves out Widgets and the search box so the buttons have room.
    let roomy = focus == "taskbar.combine";
    let widgets = !roomy && ((m.win11 && m.on("taskbar.widgets", true)) || (!m.win11 && m.k("taskbar.news") != "off" && focus.starts_with("taskbar")));
    let left = !m.win11 || m.k("taskbar.align") == "left";
    let weather_label = m.win11 || m.k("taskbar.news") == "full";
    let weather_w = if weather_label { is * 2.7 } else { is * 1.1 };
    let right_limit = if widgets && left { dots_left - weather_w - 4.0 } else { dots_left - 4.0 };
    let left_limit = if widgets && !left { 3.0 + weather_w + 4.0 } else { 3.0 };

    // Items, in order, as (width, painter).
    let combine = m.k("taskbar.combine");
    let labels = !m.win11 && combine != "always" || m.win11 && (combine == "never" || combine == "full");
    let mut items: Vec<(f32, Box<dyn Fn(f32) + '_>)> = Vec::new();
    items.push((is + 4.0, Box::new(move |x| if m.win11 { start_logo(d, x, cy, is, Color32::from_rgb(0x2b, 0x8a, 0xf6)) } else { start_logo(d, x, cy + 0.6, is * 0.85, fg) })));
    let search = if roomy { "icon" } else { m.k("taskbar.search") };
    match search {
        "hidden" => {}
        "icon" => items.push((is + 4.0, Box::new(move |x| magnifier(d, x + is * 0.5, cy + is * 0.5, is * 0.32, fg)))),
        "label" => items.push((is * 3.2, Box::new(move |x| {
            magnifier(d, x + is * 0.4, cy + is * 0.5, is * 0.28, fg);
            d.text(x + is * 0.9, cy + is * 0.5, "Search", is * 0.55, fg, Align2::LEFT_CENTER);
        }))),
        _ => {
            let w = if m.win11 { is * 4.2 } else { is * 7.0 };
            items.push((w + 4.0, Box::new(move |x| {
                let box_bg = if m.sys_dark() { Color32::from_rgb(0x2e, 0x2e, 0x2e) } else { Color32::WHITE };
                d.fill(x, cy - 0.5, w, is + 1.0, if m.win11 { is * 0.5 } else { 0.0 }, box_bg);
                magnifier(d, x + is * 0.55, cy + is * 0.5, is * 0.26, fg);
                d.text(x + is * 1.0, cy + is * 0.5, if m.win11 { "Search" } else { "Type here to search" }, is * 0.5, alpha(fg, 0.7), Align2::LEFT_CENTER);
            })));
        }
    }
    if m.on("taskbar.taskview", true) {
        items.push((is + 4.0, Box::new(move |x| {
            d.stroke(x + is * 0.12, cy + is * 0.2, is * 0.55, is * 0.5, 0.6, 0.8, fg);
            d.stroke(x + is * 0.32, cy + is * 0.32, is * 0.55, is * 0.5, 0.6, 0.8, fg);
        })));
    }
    if m.win11 && m.on("taskbar.chat", true) && focus == "taskbar.chat" {
        items.push((is + 4.0, Box::new(move |x| app_icon(d, x, cy, is, Color32::from_rgb(0x7b, 0x83, 0xeb)))));
    }
    let apps: [(&str, Color32, bool); 3] = [("Documents", Color32::from_rgb(0xf5, 0xc2, 0x42), false), ("News - Browser", Color32::from_rgb(0x1f, 0xa2, 0xe8), false), ("Inbox - Mail", Color32::from_rgb(0x2d, 0x6c, 0xdf), true)];
    let fixed: f32 = items.iter().map(|(w, _)| *w).sum();
    // Labelled buttons share what is left, like a full taskbar does.
    let label_w = if left { right_limit - left_limit } else { 2.0 * (160.0 - left_limit).min(right_limit - 160.0) };
    let label_w = ((label_w - fixed) / 3.0).clamp(is + 4.0, is * 4.6);
    let show_names = labels && label_w > is * 1.8;
    for (name, col, badge) in apps {
        let w = if labels { label_w } else { is + 4.0 };
        items.push((w, Box::new(move |x| {
            app_icon(d, x + 1.0, cy, is, col);
            if show_names {
                let max_chars = ((w - is - 5.0) / (is * 0.45 * 0.55)).max(1.0) as usize;
                let shown: String = if name.chars().count() > max_chars { name.chars().take(max_chars.saturating_sub(1)).chain(['…']).collect() } else { name.to_string() };
                d.text(x + is + 3.0, cy + is / 2.0, &shown, is * 0.45, fg, Align2::LEFT_CENTER);
            }
            d.fill(x + is * 0.3, y + h - 1.6, is * 0.45, 1.0, 0.5, accent);
            if badge && m.on("taskbar.badges", true) {
                d.circle(x + is + 0.5, cy + 1.0, is * 0.26, Color32::from_rgb(0xd1, 0x34, 0x38));
                d.text(x + is + 0.5, cy + 1.0, "3", is * 0.35, Color32::WHITE, Align2::CENTER_CENTER);
            }
            anim_glow(x);
        })));
    }
    let total: f32 = items.iter().map(|(w, _)| *w).sum();
    let mut x = if left { 3.0 } else { (160.0 - total / 2.0).min(right_limit - total).max(left_limit) };
    // Windows 11 shows Widgets at the far left when the icons are centred.
    if widgets && !left {
        weather(d, 3.0, cy, is, fg, true);
    }
    let mut endtask_x = None;
    for (i, (w, f)) in items.iter().enumerate() {
        f(x);
        if i == items.len() - 2 {
            endtask_x = Some(x);
        }
        x += w;
    }
    // Tray and clock.
    let time = if seconds { "10:24:37" } else { "10:24" };
    d.text(rx + tw / 2.0, cy + is * 0.22, time, is * 0.48, fg, Align2::CENTER_CENTER);
    d.text(rx + tw / 2.0, cy + is * 0.82, "21/12/2026", is * 0.36, fg, Align2::CENTER_CENTER);
    for i in 0..3 {
        d.circle(rx - is * 0.5 - i as f32 * is * 0.42, cy + is / 2.0, is * 0.13, alpha(fg, 0.8));
    }
    if widgets && left {
        weather(d, dots_left - weather_w, cy, is, fg, weather_label);
    }
    if focus == "taskbar.endtask" {
        if let Some(ex) = endtask_x {
            let ex = ex.min(230.0);
            let mbg = app_colours(m.sys_dark());
            d.fill(ex - 10.0, y - 44.0, 70.0, 40.0, 3.0, mbg.bg);
            d.stroke(ex - 10.0, y - 44.0, 70.0, 40.0, 3.0, 0.6, mbg.line);
            d.text(ex - 4.0, y - 36.0, "Pin to taskbar", 5.5, mbg.fg, Align2::LEFT_CENTER);
            d.text(ex - 4.0, y - 26.0, "Close window", 5.5, mbg.fg, Align2::LEFT_CENTER);
            if m.on("taskbar.endtask", false) {
                d.fill(ex - 7.0, y - 21.0, 64.0, 10.0, 2.0, alpha(accent, 0.25));
                d.text(ex - 4.0, y - 16.0, "End task", 5.5, mbg.fg, Align2::LEFT_CENTER);
            }
        }
    }
}

fn magnifier(d: &D, x: f32, y: f32, r: f32, c: Color32) {
    d.ring(x - r * 0.15, y - r * 0.15, r, (r * 0.35 * d.u).max(0.8), c);
    d.line(x + r * 0.55, y + r * 0.55, x + r * 1.2, y + r * 1.2, r * 0.3, c);
}

fn weather(d: &D, x: f32, cy: f32, is: f32, fg: Color32, label: bool) {
    d.circle(x + is * 0.5, cy + is * 0.5, is * 0.32, Color32::from_rgb(0xf6, 0xc3, 0x3b));
    if label {
        d.text(x + is * 1.1, cy + is * 0.5, "18°C", is * 0.5, fg, Align2::LEFT_CENTER);
    }
}

fn taskbar_scene(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    // Zoomed: the taskbar is shown larger than on a real screen.
    if focus == "fx.taskbar_anim" {
        d.text(160.0, 60.0, if m.on("fx.taskbar_anim", true) { "Buttons glow and slide as windows open" } else { "Buttons change without animation" }, 9.0, Color32::WHITE, Align2::CENTER_CENTER);
    }
    taskbar(d, m, 168.0, 32.0, focus);
}

fn clock_scene(d: &D, m: &Mock, pics: &Pics) {
    wallpaper(d, m, pics);
    let bg = shell_bg(m);
    let fg = shell_fg(m);
    d.fill(150.0, 60.0, 170.0, 80.0, 0.0, bg);
    let seconds = m.on("taskbar.seconds", false);
    d.text(250.0, 86.0, if seconds { "10:24:37" } else { "10:24" }, 22.0, fg, Align2::CENTER_CENTER);
    d.text(250.0, 114.0, "21/12/2026", 14.0, fg, Align2::CENTER_CENTER);
    for i in 0..3 {
        d.circle(190.0 - i as f32 * 16.0, 100.0, 4.0, alpha(fg, 0.8));
    }
}

// ---------------------------------------------------------------- windows

/// An app window (Settings-like).
fn app_window(d: &D, m: &Mock, x: f32, y: f32, w: f32, h: f32, title: &str) {
    let s = app_colours(m.apps_dark());
    let accent = m.accent();
    if m.on("fx.shadow", true) {
        for i in 1..5 {
            let e = i as f32 * 1.6;
            d.fill(x - e + 1.0, y - e + 3.0, w + 2.0 * e, h + 2.0 * e, 4.0 + e, alpha(Color32::BLACK, 0.07));
        }
    }
    let mut bg = s.bg;
    if m.win11 && m.transparency() {
        // Mica: a faint hint of the wallpaper.
        bg = mix(bg, picture_colours(m.k("desktop.wallpaper")).0, 0.06);
    }
    d.fill(x, y, w, h, 4.0, bg);
    let tb = m.on("theme.accent_titlebars", false);
    let th = 12.0;
    if tb {
        d.fill(x, y, w, th, 4.0, accent);
        d.fill(x, y + th - 4.0, w, 4.0, 0.0, accent);
    }
    let tfg = if tb { if (accent.r() as u32 * 299 + accent.g() as u32 * 587 + accent.b() as u32 * 114) / 1000 > 150 { Color32::BLACK } else { Color32::WHITE } } else { s.fg };
    d.text(x + 5.0, y + th / 2.0, title, 5.5, tfg, Align2::LEFT_CENTER);
    for (i, ch) in ["✕", "☐", "—"].iter().enumerate() {
        d.text(x + w - 6.0 - i as f32 * 10.0, y + th / 2.0, ch, 5.0, tfg, Align2::CENTER_CENTER);
    }
    d.stroke(x, y, w, h, 4.0, 0.8, if tb { accent } else { s.line });
    // Sidebar with a selected item.
    let sy = y + th + 6.0;
    for i in 0..5 {
        let iy = sy + i as f32 * 10.0;
        if i == 1 {
            d.fill(x + 4.0, iy - 1.0, w * 0.28, 8.0, 2.0, s.sub);
            d.fill(x + 4.0, iy + 1.0, 1.2, 4.0, 0.6, accent);
        }
        d.fill(x + 9.0, iy + 2.0, w * 0.17, 2.4, 1.0, alpha(s.fg, 0.55));
    }
    // Content: heading, rows with a switch and a button.
    let cx = x + w * 0.34;
    let cw = w * 0.6;
    d.fill(cx, sy, cw * 0.45, 4.5, 1.5, alpha(s.fg, 0.85));
    for i in 0..3 {
        let ry = sy + 10.0 + i as f32 * 14.0;
        d.fill(cx, ry, cw, 11.0, 2.5, s.sub);
        d.fill(cx + 4.0, ry + 4.0, cw * 0.4, 2.4, 1.0, alpha(s.fg, 0.6));
        if i == 0 {
            d.fill(cx + cw - 16.0, ry + 3.0, 12.0, 5.5, 2.75, accent);
            d.circle(cx + cw - 7.0, ry + 5.75, 1.8, Color32::WHITE);
        } else if i == 1 {
            d.fill(cx + cw - 22.0, ry + 2.5, 18.0, 6.5, 2.0, accent);
        } else {
            d.stroke(cx + cw - 16.0, ry + 3.0, 12.0, 5.5, 2.75, 0.6, s.fg);
            d.circle(cx + cw - 13.0, ry + 5.75, 1.6, s.fg);
        }
    }
    // Scroll bar.
    if m.on("fx.scrollbars", false) {
        d.fill(x + w - 4.0, y + th + 2.0, 2.5, h - th - 4.0, 1.2, alpha(s.fg, 0.12));
        d.fill(x + w - 4.0, y + th + 4.0, 2.5, (h - th) * 0.35, 1.2, alpha(s.fg, 0.45));
    } else {
        d.fill(x + w - 2.5, y + th + 4.0, 0.8, (h - th) * 0.35, 0.4, alpha(s.fg, 0.35));
    }
}

fn window_scene(d: &D, m: &Mock, pics: &Pics) {
    wallpaper(d, m, pics);
    app_window(d, m, 40.0, 22.0, 240.0, 140.0, "Settings");
    taskbar(d, m, 184.0, 16.0, "");
}

// ---------------------------------------------------------------- desktop

fn desktop(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    if focus.starts_with("desktop.wallpaper") {
        taskbar(d, m, 184.0, 16.0, "");
        return;
    }
    if focus == "theme.schedule" {
        schedule_strip(d, m);
        taskbar(d, m, 184.0, 16.0, "");
        return;
    }
    app_window(d, m, 150.0, 20.0, 150.0, 110.0, "Notepad");
    start_menu(d, m, 20.0, 34.0, 120.0, 146.0, true);
    taskbar(d, m, 184.0, 16.0, "");
}

fn schedule_strip(d: &D, m: &Mock) {
    let key = m.k("theme.schedule");
    let (l, dk) = crate::schedule::parse(key).unwrap_or((0, 0));
    d.fill(20.0, 40.0, 280.0, 90.0, 8.0, alpha(Color32::BLACK, 0.45));
    d.text(160.0, 54.0, if key == "off" || key.is_empty() { "No schedule: light and dark stay as you set them" } else { "Every day" }, 8.0, Color32::WHITE, Align2::CENTER_CENTER);
    let (x0, w) = (34.0, 252.0);
    for h in 0..24 {
        let t = h * 60;
        let light = key != "off" && !key.is_empty() && crate::schedule::light_now(l, dk, t + 30);
        let c = if key == "off" || key.is_empty() { Color32::from_rgb(0x55, 0x55, 0x55) } else if light { Color32::from_rgb(0xf4, 0xf4, 0xf4) } else { Color32::from_rgb(0x1c, 0x1c, 0x2a) };
        d.fill(x0 + w * h as f32 / 24.0, 70.0, w / 24.0 - 0.6, 26.0, 1.0, c);
    }
    for h in [0, 6, 12, 18] {
        d.text(x0 + w * h as f32 / 24.0, 104.0, &format!("{h:02}:00"), 6.0, Color32::WHITE, Align2::LEFT_CENTER);
    }
    if key != "off" && !key.is_empty() {
        d.text(160.0, 118.0, &format!("☀ light from {}    ☾ dark from {}", crate::schedule::hm(l), crate::schedule::hm(dk)), 7.0, Color32::WHITE, Align2::CENTER_CENTER);
    }
}

// ---------------------------------------------------------------- Start

fn start_menu(d: &D, m: &Mock, x: f32, y: f32, w: f32, h: f32, small: bool) {
    let bg = shell_bg(m);
    let fg = shell_fg(m);
    let solid = if m.sys_dark() { Color32::from_rgb(0x2a, 0x2a, 0x2a) } else { Color32::WHITE };
    d.fill(x, y, w, h, 5.0, bg);
    d.stroke(x, y, w, h, 5.0, 0.5, alpha(fg, 0.15));
    let f = if small { 0.8 } else { 1.0 };
    if !m.win11 {
        // Windows 10: app list on the left, tiles on the right.
        let mut yy = y + 8.0;
        if m.on("start.most_used", true) {
            d.text(x + 6.0, yy, "Most used", 5.0 * f, fg, Align2::LEFT_CENTER);
            yy += 8.0;
            for c in [0xf5c242u32, 0x1fa2e8, 0x2d6cdf] {
                app_icon(d, x + 6.0, yy - 3.0, 6.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
                d.fill(x + 15.0, yy - 1.0, 22.0, 2.0, 1.0, alpha(fg, 0.5));
                yy += 9.0;
            }
        }
        if m.on("start.suggestions10", true) {
            d.text(x + 6.0, yy + 2.0, "Suggested", 5.0 * f, fg, Align2::LEFT_CENTER);
            app_icon(d, x + 6.0, yy + 6.0, 6.0, Color32::from_rgb(0xe8, 0x11, 0x23));
            d.fill(x + 15.0, yy + 8.0, 22.0, 2.0, 1.0, alpha(fg, 0.5));
        }
        let accent = m.accent();
        for r in 0..4 {
            for c in 0..3 {
                d.fill(x + w * 0.45 + c as f32 * (w * 0.17), y + 10.0 + r as f32 * (w * 0.17), w * 0.15, w * 0.15, 0.0, mix(accent, Color32::BLACK, 0.1 * ((r + c) % 3) as f32));
            }
        }
        return;
    }
    // Windows 11.
    d.fill(x + 6.0, y + 6.0, w - 12.0, 9.0 * f, 4.5 * f, solid);
    magnifier(d, x + 11.0, y + 6.0 + 4.5 * f, 1.8, fg);
    let layout = m.k("start.layout");
    let (pin_rows, rec_rows) = match layout {
        "pins" => (4, 1),
        "recs" => (2, 3),
        _ => (3, 2),
    };
    let mut yy = y + 22.0 * f;
    d.text(x + 8.0, yy, "Pinned", 5.5 * f, fg, Align2::LEFT_CENTER);
    yy += 6.0;
    let cols = 6;
    let cell = (w - 16.0) / cols as f32;
    let palette = [0x1fa2e8u32, 0xf5c242, 0x2d6cdf, 0x10893e, 0xe3008c, 0x744da9, 0xff8c00, 0x0099bc, 0xd13438, 0x68768a, 0x00b294, 0x6b69d6];
    for r in 0..pin_rows {
        for c in 0..cols {
            let col = palette[(r * cols + c) % palette.len()];
            app_icon(d, x + 8.0 + c as f32 * cell + cell * 0.22, yy + r as f32 * cell * 0.95, cell * 0.5, Color32::from_rgb((col >> 16) as u8, (col >> 8) as u8, col as u8));
        }
    }
    yy += pin_rows as f32 * cell * 0.95 + 4.0;
    d.text(x + 8.0, yy, "Recommended", 5.5 * f, fg, Align2::LEFT_CENTER);
    yy += 5.0;
    let mut recs: Vec<(&str, Color32)> = Vec::new();
    if m.on("start.recent_files", true) {
        recs.extend([("Report.docx", Color32::from_rgb(0x2b, 0x57, 0x9a)), ("Budget 2027.xlsx", Color32::from_rgb(0x21, 0x73, 0x46)), ("Holiday.jpg", Color32::from_rgb(0xe8, 0x84, 0x2b))]);
    }
    if m.on("start.tips", true) {
        recs.insert(0, ("Get Started: Welcome to Windows", Color32::from_rgb(0x00, 0x78, 0xd4)));
    }
    if recs.is_empty() {
        d.text(x + w / 2.0, yy + 8.0, "Nothing to recommend", 4.6 * f, alpha(fg, 0.6), Align2::CENTER_CENTER);
    }
    let rw = (w - 16.0) / 2.0;
    for (i, (name, c)) in recs.iter().take(rec_rows * 2).enumerate() {
        let (cx, cy) = (x + 8.0 + (i % 2) as f32 * rw, yy + (i / 2) as f32 * 9.0 * f);
        d.fill(cx, cy + 1.0, 5.0 * f, 6.0 * f, 1.0, *c);
        d.text(cx + 7.0 * f, cy + 4.0 * f, name, 4.0 * f, fg, Align2::LEFT_CENTER);
    }
    // Account and power at the bottom.
    let by = y + h - 9.0;
    d.line(x, by - 4.0, x + w, by - 4.0, 0.3, alpha(fg, 0.15));
    d.circle(x + 12.0, by, 3.5, Color32::from_rgb(0x8a, 0x8a, 0x95));
    d.text(x + 18.0, by, "Alex", 4.6 * f, fg, Align2::LEFT_CENTER);
    if m.on("start.account", true) {
        d.circle(x + 14.5, by - 2.5, 1.5, Color32::from_rgb(0xff, 0x8c, 0x00));
    }
    d.ring(x + w - 10.0, by, 2.6, 0.8, fg);
}

fn start_scene(d: &D, m: &Mock, pics: &Pics) {
    wallpaper(d, m, pics);
    let w = 180.0;
    let x = if m.win11 && m.k("taskbar.align") != "left" { 160.0 - w / 2.0 } else { 4.0 };
    start_menu(d, m, x, 8.0, w, 168.0, false);
    taskbar(d, m, 184.0, 16.0, "");
}

// ---------------------------------------------------------------- File Explorer

fn explorer_scene(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    let s = app_colours(m.apps_dark());
    let accent = m.accent();
    let (x, y, w, h) = (12.0, 8.0, 296.0, 172.0);
    if m.on("fx.shadow", true) {
        d.fill(x - 2.0, y + 1.0, w + 4.0, h + 4.0, 6.0, alpha(Color32::BLACK, 0.15));
    }
    d.fill(x, y, w, h, 4.0, s.bg);
    d.stroke(x, y, w, h, 4.0, 0.6, s.line);
    let place = match m.k("explorer.launchto") {
        "thispc" => "This PC",
        "downloads" => "Downloads",
        _ => {
            if m.win11 {
                "Home"
            } else {
                "Quick access"
            }
        }
    };
    let home = place == "Home" || place == "Quick access";
    let home_view = matches!(focus, "explorer.recent" | "explorer.frequent") || (focus == "explorer.launchto" && home);
    let folder = if home_view || focus == "explorer.launchto" { place } else { "Projects" };
    let full = if m.on("explorer.fullpath", false) {
        match folder {
            "Projects" => r"C:\Users\Alex\Documents\Projects".to_string(),
            "Downloads" => r"C:\Users\Alex\Downloads".to_string(),
            other => other.to_string(),
        }
    } else {
        folder.to_string()
    };
    // Title (tab) and toolbar.
    d.fill(x + 4.0, y + 2.0, 110.0, 11.0, 3.0, s.sub);
    d.text(x + 8.0, y + 7.5, &full, 5.5, s.fg, Align2::LEFT_CENTER);
    d.line(x, y + 14.0, x + w, y + 14.0, 0.4, s.line);
    for i in 0..6 {
        d.fill(x + 8.0 + i as f32 * 14.0, y + 18.0, 8.0, 6.0, 1.5, alpha(s.fg, 0.35));
    }
    d.line(x, y + 28.0, x + w, y + 28.0, 0.4, s.line);
    // Navigation pane.
    let nav = ["Home", "Gallery", "Desktop", "Downloads", "Documents", "This PC", "Network"];
    for (i, n) in nav.iter().enumerate() {
        let ny = y + 36.0 + i as f32 * 11.0;
        let sel = if home_view || focus == "explorer.launchto" { *n == place || (place == "Quick access" && *n == "Home") } else { *n == "Documents" };
        if sel {
            d.fill(x + 3.0, ny - 4.5, 62.0, 9.0, 2.0, s.sub);
            d.fill(x + 3.0, ny - 2.5, 1.2, 5.0, 0.6, accent);
        }
        let label = if *n == "Home" && !m.win11 { "Quick access" } else { n };
        d.text(x + 9.0, ny, label, 5.2, s.fg, Align2::LEFT_CENTER);
    }
    d.line(x + 70.0, y + 28.0, x + 70.0, y + h, 0.4, s.line);
    let cx = x + 76.0;
    let mut cy = y + 34.0;
    if m.on("explorer.sync_tips", true) && focus == "explorer.sync_tips" {
        d.fill(cx, cy, w - 82.0, 12.0, 2.0, alpha(Color32::from_rgb(0x00, 0x78, 0xd4), 0.18));
        d.text(cx + 4.0, cy + 6.0, "OneDrive: get 100 GB of storage for your files. Learn more", 5.0, s.fg, Align2::LEFT_CENTER);
        cy += 16.0;
    }
    if home_view {
        if m.on("explorer.frequent", true) {
            d.text(cx, cy + 3.0, if m.win11 { "Quick access" } else { "Frequent folders" }, 6.0, s.fg, Align2::LEFT_CENTER);
            for (i, n) in ["Desktop", "Downloads", "Projects", "Pictures"].iter().enumerate() {
                let fx = cx + i as f32 * 52.0;
                d.fill(fx, cy + 9.0, 48.0, 22.0, 3.0, s.sub);
                d.fill(fx + 4.0, cy + 13.0, 10.0, 8.0, 1.5, Color32::from_rgb(0xf5, 0xc2, 0x42));
                d.text(fx + 4.0, cy + 26.0, n, 4.8, s.fg, Align2::LEFT_CENTER);
            }
            cy += 38.0;
        }
        if m.on("explorer.recent", true) {
            d.text(cx, cy + 3.0, "Recent", 6.0, s.fg, Align2::LEFT_CENTER);
            for (i, n) in ["Report.docx", "Budget 2027.xlsx", "Holiday.jpg"].iter().enumerate() {
                let ry = cy + 12.0 + i as f32 * 10.0;
                d.fill(cx, ry - 3.0, 5.0, 6.0, 1.0, Color32::from_rgb(0x2b, 0x57, 0x9a));
                d.text(cx + 9.0, ry, n, 5.0, s.fg, Align2::LEFT_CENTER);
            }
        }
        if !m.on("explorer.frequent", true) && !m.on("explorer.recent", true) {
            d.text(cx + 100.0, cy + 40.0, "Favourites only: nothing recent is shown", 5.5, alpha(s.fg, 0.6), Align2::CENTER_CENTER);
        }
        return;
    }
    // Details list.
    d.text(cx + 12.0, cy, "Name", 5.0, alpha(s.fg, 0.6), Align2::LEFT_CENTER);
    d.text(cx + 120.0, cy, "Date modified", 5.0, alpha(s.fg, 0.6), Align2::LEFT_CENTER);
    d.text(cx + 180.0, cy, "Type", 5.0, alpha(s.fg, 0.6), Align2::LEFT_CENTER);
    cy += 6.0;
    let ext = m.k("explorer.ext") == "show";
    let hidden = m.k("explorer.hidden") == "show";
    let sup = m.on("explorer.superhidden", false);
    let compact = m.on("explorer.compact", false);
    let checks = m.on("explorer.checkboxes", false);
    let row = if compact { 8.5 } else { 11.5 };
    let files: [(&str, &str, &str, u32, u8); 7] = [
        ("Old drafts", "", "File folder", 0xf5c242, 1),
        ("Assets", "", "File folder", 0xf5c242, 0),
        ("Report", ".docx", "Word document", 0x2b579a, 0),
        ("Holiday", ".jpg", "JPEG image", 0xe8842b, 0),
        ("setup", ".exe", "Application", 0x68768a, 0),
        ("invoice.pdf", ".exe", "Application", 0xd13438, 0),
        ("desktop", ".ini", "Configuration settings", 0x9a9a9a, 2),
    ];
    for (i, (name, e, kind, col, hid)) in files.iter().enumerate() {
        if *hid == 1 && !hidden || *hid == 2 && !sup {
            continue;
        }
        let a = if *hid > 0 { 0.5 } else { 1.0 };
        let fg = alpha(s.fg, a);
        if i == 2 {
            d.fill(cx - 2.0, cy - 1.0, w - 80.0, row, 2.0, alpha(accent, 0.18));
        }
        let mut nx = cx;
        if checks {
            d.stroke(cx, cy + row / 2.0 - 2.5, 5.0, 5.0, 1.0, 0.6, fg);
            if i == 2 {
                d.fill(cx, cy + row / 2.0 - 2.5, 5.0, 5.0, 1.0, accent);
            }
            nx += 7.0;
        }
        d.fill(nx + 1.0, cy + row / 2.0 - 3.0, 6.0, 6.0, 1.2, alpha(Color32::from_rgb((*col >> 16) as u8, (*col >> 8) as u8, *col as u8), a));
        let shown = if ext || e.is_empty() { format!("{name}{e}") } else { name.to_string() };
        d.text(nx + 11.0, cy + row / 2.0, &shown, 5.2, fg, Align2::LEFT_CENTER);
        d.text(cx + 120.0, cy + row / 2.0, "18/12/2026 09:12", 4.8, alpha(fg, 0.75), Align2::LEFT_CENTER);
        d.text(cx + 180.0, cy + row / 2.0, kind, 4.8, alpha(fg, 0.75), Align2::LEFT_CENTER);
        if *name == "invoice.pdf" && focus == "explorer.ext" {
            d.text(cx + 66.0, cy + row / 2.0, if ext { "← really a program!" } else { "← looks like a PDF" }, 4.8, Color32::from_rgb(0xff, 0x6b, 0x5b), Align2::LEFT_CENTER);
        }
        cy += row;
    }
}

// ---------------------------------------------------------------- menus

fn menu_scene(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    let s = app_colours(m.apps_dark());
    let classic = m.on("explorer.classic_menu", false) || !m.win11;
    // The file that was right-clicked.
    d.fill(30.0, 30.0, 16.0, 20.0, 2.0, Color32::from_rgb(0x2b, 0x57, 0x9a));
    d.text(38.0, 57.0, "Report.docx", 5.5, Color32::WHITE, Align2::CENTER_CENTER);
    let x = 60.0;
    let y = 22.0;
    let items: Vec<&str> = if classic {
        vec!["Open", "Edit", "New", "Print", "Open with", "Share", "Give access to", "Restore previous versions", "Send to", "Cut", "Copy", "Create shortcut", "Delete", "Rename", "Properties"]
    } else {
        vec!["Open", "Open with", "Compress to ZIP file", "Copy as path", "Properties", "Show more options"]
    };
    let ih = if classic { 10.0 } else { 13.0 };
    let w = if classic { 104.0 } else { 120.0 };
    let top = if classic { 0.0 } else { 16.0 };
    let h = top + items.len() as f32 * ih + 6.0;
    let animate = m.on("fx.menu", true) && focus == "fx.menu";
    if animate {
        for i in 1..3 {
            d.fill(x, y - i as f32 * 6.0, w, h, 4.0, alpha(s.bg, 0.15));
        }
        d.text(x + w + 6.0, y + 10.0, "fades in", 6.0, Color32::WHITE, Align2::LEFT_CENTER);
    } else if focus == "fx.menu" {
        d.text(x + w + 6.0, y + 10.0, "appears at once", 6.0, Color32::WHITE, Align2::LEFT_CENTER);
    }
    d.fill(x - 1.0, y + 1.5, w + 2.0, h + 1.0, 5.0, alpha(Color32::BLACK, 0.25));
    d.fill(x, y, w, h, if classic { 1.0 } else { 5.0 }, s.bg);
    d.stroke(x, y, w, h, if classic { 1.0 } else { 5.0 }, 0.5, s.line);
    if !classic {
        for i in 0..5 {
            d.fill(x + 8.0 + i as f32 * 14.0, y + 5.0, 7.0, 7.0, 1.5, alpha(s.fg, 0.55));
        }
        d.line(x + 4.0, y + 15.0, x + w - 4.0, y + 15.0, 0.4, s.line);
    }
    for (i, it) in items.iter().enumerate() {
        let iy = y + top + 3.0 + i as f32 * ih + ih / 2.0;
        if !classic {
            d.fill(x + 7.0, iy - 2.5, 5.0, 5.0, 1.0, alpha(s.fg, 0.5));
        }
        let more = *it == "Show more options";
        if more {
            d.line(x + 4.0, iy - ih / 2.0, x + w - 4.0, iy - ih / 2.0, 0.4, s.line);
        }
        d.text(x + if classic { 8.0 } else { 16.0 }, iy, it, if classic { 5.0 } else { 5.6 }, s.fg, Align2::LEFT_CENTER);
        if classic && matches!(*it, "New" | "Open with" | "Share" | "Give access to" | "Send to") {
            d.text(x + w - 6.0, iy, "›", 6.0, s.fg, Align2::CENTER_CENTER);
        }
    }
    if focus == "explorer.classic_menu" {
        d.text(250.0, 120.0, if classic { "Everything at once" } else { "Short menu;" }, 8.0, Color32::WHITE, Align2::CENTER_CENTER);
        if !classic {
            d.text(250.0, 132.0, "the rest is one click away", 6.5, Color32::WHITE, Align2::CENTER_CENTER);
        }
    }
}

// ---------------------------------------------------------------- desktop icons

fn desk_icon(d: &D, m: &Mock, x: f32, y: f32, name: &str, c: Color32) {
    app_icon(d, x + 6.0, y, 14.0, c);
    if m.on("fx.iconshadow", true) {
        d.text(x + 13.6, y + 21.6, name, 5.0, alpha(Color32::BLACK, 0.85), Align2::CENTER_CENTER);
    }
    d.text(x + 13.0, y + 21.0, name, 5.0, Color32::WHITE, Align2::CENTER_CENTER);
}

fn icons_scene(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    taskbar(d, m, 184.0, 16.0, "");
    if m.k("desktop.icons") == "hide" {
        d.text(160.0, 90.0, "No icons: the desktop shows only the picture", 8.0, Color32::WHITE, Align2::CENTER_CENTER);
        return;
    }
    let mut list: Vec<(&str, Color32)> = Vec::new();
    if m.k("desktop.thispc") == "show" {
        list.push(("This PC", Color32::from_rgb(0x4a, 0x9b, 0xe8)));
    }
    if m.k("desktop.recycle") != "hide" {
        list.push(("Recycle Bin", Color32::from_rgb(0xc8, 0xd2, 0xdc)));
    }
    if m.k("desktop.userfiles") == "show" {
        list.push(("Alex", Color32::from_rgb(0xf5, 0xc2, 0x42)));
    }
    if m.k("desktop.network") == "show" {
        list.push(("Network", Color32::from_rgb(0x38, 0xb2, 0xc8)));
    }
    if m.k("desktop.control") == "show" {
        list.push(("Control Panel", Color32::from_rgb(0x58, 0x8c, 0xd8)));
    }
    list.push(("Notes.txt", Color32::from_rgb(0xf0, 0xf0, 0xf0)));
    list.push(("Photos", Color32::from_rgb(0xf5, 0xc2, 0x42)));
    for (i, (n, c)) in list.iter().enumerate() {
        let (col, row) = (i / 5, i % 5);
        desk_icon(d, m, 8.0 + col as f32 * 34.0, 8.0 + row as f32 * 33.0, n, *c);
    }
    if focus == "fx.selrect" {
        let (x, y, w, h) = (4.0, 70.0, 70.0, 56.0);
        if m.on("fx.selrect", true) {
            d.fill(x, y, w, h, 0.0, alpha(m.accent(), 0.30));
            d.stroke(x, y, w, h, 0.0, 0.8, m.accent());
        } else {
            d.dashed(x, y, w, h, Color32::WHITE);
        }
    }
}

// ---------------------------------------------------------------- pointers

fn arrow_points(x: f32, y: f32, s: f32) -> [(f32, f32); 7] {
    [(x, y), (x, y + 17.0 * s), (x + 4.0 * s, y + 13.0 * s), (x + 7.0 * s, y + 19.5 * s), (x + 9.6 * s, y + 18.4 * s), (x + 6.8 * s, y + 12.0 * s), (x + 12.0 * s, y + 12.0 * s)]
}

/// A pointer drawn from two convex parts (Shape::convex_polygon cannot do the arrow in one).
fn arrow(d: &D, x: f32, y: f32, s: f32, fill: Color32, outline: Color32, shadow: bool) {
    let a = arrow_points(x, y, s);
    let parts = |pts: &[(f32, f32); 7], f: Color32, st: Stroke| {
        d.poly(&[pts[0], pts[1], pts[2], pts[5], pts[6]], f, st);
        d.poly(&[pts[2], pts[3], pts[4], pts[5]], f, st);
    };
    if shadow {
        let sh = arrow_points(x + 1.6 * s, y + 1.6 * s, s);
        parts(&sh, alpha(Color32::BLACK, 0.3), Stroke::NONE);
    }
    parts(&a, fill, Stroke::NONE);
    let pts: Vec<Pos2> = a.iter().chain(std::iter::once(&a[0])).map(|(px, py)| d.pt(*px, *py)).collect();
    d.p.add(Shape::line(pts, Stroke::new((0.9 * s * d.u).max(0.8), outline)));
}

fn cursor_style(m: &Mock) -> (u8, f32) {
    let name = m.k("mouse.scheme").to_lowercase();
    let kind = if name.contains("black") {
        1
    } else if name.contains("inverted") {
        2
    } else {
        0
    };
    let mut scale = if name.contains("extra large") {
        2.0
    } else if name.contains("large") {
        1.5
    } else {
        1.0
    };
    let size: f32 = m.k("mouse.size").parse().unwrap_or(1.0);
    scale *= (32.0 + (size - 1.0) * 16.0) / 32.0;
    (kind, scale)
}

fn cursor_scene(d: &D, m: &Mock, _focus: &str) {
    d.fill(0.0, 0.0, 160.0, 200.0, 0.0, Color32::from_rgb(0xf3, 0xf3, 0xf3));
    d.fill(160.0, 0.0, 160.0, 200.0, 0.0, Color32::from_rgb(0x1e, 0x1e, 0x22));
    d.text(80.0, 188.0, "on a light page", 7.0, Color32::from_rgb(0x55, 0x55, 0x55), Align2::CENTER_CENTER);
    d.text(240.0, 188.0, "on a dark page", 7.0, Color32::from_rgb(0xaa, 0xaa, 0xaa), Align2::CENTER_CENTER);
    let (kind, scale) = cursor_style(m);
    let s = 2.2 * scale.min(4.0);
    let shadow = m.on("fx.cursorshadow", true);
    for (cx, light_bg) in [(80.0, true), (240.0, false)] {
        let (fill, line) = match kind {
            1 => (Color32::BLACK, Color32::WHITE),
            2 => {
                if light_bg {
                    (Color32::BLACK, Color32::BLACK)
                } else {
                    (Color32::WHITE, Color32::WHITE)
                }
            }
            _ => (Color32::WHITE, Color32::BLACK),
        };
        arrow(d, cx - 6.0 * s, 90.0 - 10.0 * s, s, fill, line, shadow && kind != 2);
    }
}

fn mouse_scene(d: &D, m: &Mock, focus: &str) {
    let bg = Color32::from_rgb(0x26, 0x2a, 0x33);
    d.fill(0.0, 0.0, 320.0, 200.0, 0.0, bg);
    let white = Color32::WHITE;
    let (kind, scale) = cursor_style(m);
    let (fill, line) = if kind == 1 { (Color32::BLACK, white) } else { (white, Color32::BLACK) };
    let s = 1.3 * scale.min(3.0);
    match focus {
        "mouse.speed" | "mouse.precision" => {
            let speed: f32 = m.k("mouse.speed").parse().unwrap_or(10.0);
            let accel = m.on("mouse.precision", true);
            d.text(20.0, 22.0, "Move the mouse this far…", 7.0, white, Align2::LEFT_CENTER);
            d.fill(20.0, 30.0, 60.0, 6.0, 3.0, alpha(white, 0.4));
            d.text(20.0, 56.0, "…and the pointer moves:", 7.0, white, Align2::LEFT_CENTER);
            for (i, (label, fast)) in [("slowly", 0.6f32), ("quickly", 1.8f32)].iter().enumerate() {
                let factor = speed / 10.0 * if accel { *fast } else { 1.0 };
                let len = (60.0 * factor * if accel { 1.0 } else { 1.1 }).min(270.0);
                let y = 70.0 + i as f32 * 26.0;
                d.fill(20.0, y, len, 8.0, 4.0, m.accent());
                d.text(24.0 + len, y + 4.0, label, 6.0, white, Align2::LEFT_CENTER);
            }
            d.text(20.0, 140.0, if accel { "Fast moves go further (enhance precision on)" } else { "Same distance at any speed (precision off)" }, 6.5, alpha(white, 0.8), Align2::LEFT_CENTER);
        }
        "mouse.sonar" => {
            if m.on("mouse.sonar", false) {
                for i in 0..3 {
                    d.ring(160.0, 100.0, 18.0 + i as f32 * 14.0, 1.4, alpha(white, 0.7 - i as f32 * 0.2));
                }
                d.text(160.0, 180.0, "Press Ctrl: rings show where the pointer is", 7.0, white, Align2::CENTER_CENTER);
            } else {
                d.text(160.0, 180.0, "Ctrl does nothing special", 7.0, white, Align2::CENTER_CENTER);
            }
            arrow(d, 160.0, 100.0, s, fill, line, false);
        }
        "mouse.snap" => {
            let dlg = app_colours(m.apps_dark());
            d.fill(80.0, 50.0, 160.0, 90.0, 5.0, dlg.bg);
            d.text(92.0, 70.0, "Save changes to Notes.txt?", 7.0, dlg.fg, Align2::LEFT_CENTER);
            d.fill(150.0, 112.0, 40.0, 14.0, 3.0, m.accent());
            d.text(170.0, 119.0, "Save", 6.0, white, Align2::CENTER_CENTER);
            d.fill(194.0, 112.0, 40.0, 14.0, 3.0, dlg.sub);
            d.text(214.0, 119.0, "Cancel", 6.0, dlg.fg, Align2::CENTER_CENTER);
            if m.on("mouse.snap", false) {
                arrow(d, 172.0, 118.0, s, fill, line, false);
            } else {
                arrow(d, 40.0, 160.0, s, fill, line, false);
            }
        }
        _ => {
            if m.on("mouse.trails", false) {
                for i in (1..7).rev() {
                    let t = i as f32;
                    arrow(d, 160.0 - t * 18.0, 100.0 + t * 8.0, s, alpha(fill, 0.5 - t * 0.06), alpha(line, 0.5 - t * 0.06), false);
                }
            }
            arrow(d, 160.0, 100.0, s, fill, line, m.on("fx.cursorshadow", true));
            d.text(160.0, 180.0, if m.on("mouse.trails", false) { "A trail follows the pointer" } else { "No trail" }, 7.0, white, Align2::CENTER_CENTER);
        }
    }
}

fn wheel_scene(d: &D, m: &Mock, focus: &str) {
    let s = app_colours(m.apps_dark());
    let accent = m.accent();
    d.fill(0.0, 0.0, 320.0, 200.0, 0.0, Color32::from_rgb(0x26, 0x2a, 0x33));
    if focus == "mouse.inactive_scroll" {
        d.fill(20.0, 20.0, 170.0, 150.0, 4.0, s.bg);
        d.text(28.0, 30.0, "Article (behind)", 6.0, s.fg, Align2::LEFT_CENTER);
        for i in 0..10 {
            d.fill(28.0, 42.0 + i as f32 * 11.0, 120.0, 3.0, 1.5, alpha(s.fg, 0.4));
        }
        d.fill(130.0, 60.0, 170.0, 120.0, 4.0, s.sub);
        d.stroke(130.0, 60.0, 170.0, 120.0, 4.0, 1.0, accent);
        d.text(138.0, 70.0, "Chat (active)", 6.0, s.fg, Align2::LEFT_CENTER);
        arrow(d, 70.0, 110.0, 1.3, Color32::WHITE, Color32::BLACK, false);
        let on = m.on("mouse.inactive_scroll", true);
        d.text(70.0, 160.0, if on { "↕ scrolls" } else { "✕ does not scroll" }, 7.0, if on { Color32::from_rgb(0x22, 0xc5, 0x5e) } else { Color32::from_rgb(0xff, 0x6b, 0x5b) }, Align2::CENTER_CENTER);
        return;
    }
    d.fill(60.0, 10.0, 200.0, 180.0, 4.0, s.bg);
    let lines = m.k("mouse.wheel");
    let n: usize = match lines {
        "page" => 15,
        other => other.parse().unwrap_or(3),
    };
    for i in 0..15 {
        let y = 18.0 + i as f32 * 11.0;
        if i < n {
            d.fill(64.0, y - 2.0, 192.0, 9.0, 1.0, alpha(accent, 0.22));
        }
        d.fill(70.0, y + 1.0, if i % 4 == 3 { 110.0 } else { 170.0 }, 3.0, 1.5, alpha(s.fg, 0.45));
    }
    d.text(290.0, 100.0, &format!("{} per notch", if lines == "page" { "one screen".to_string() } else { format!("{n} line{}", if n == 1 { "" } else { "s" }) }), 6.5, Color32::WHITE, Align2::CENTER_CENTER);
}

// ---------------------------------------------------------------- text

/// A 7 x 9 bitmap of the letter "e", 1 = ink.
const GLYPH: [&str; 9] = ["       ", "  ###  ", " #   # ", "#     #", "#######", "#      ", "#     #", " #####  ", "       "];

fn text_scene(d: &D, m: &Mock) {
    let page = Color32::WHITE;
    d.fill(0.0, 0.0, 320.0, 200.0, 0.0, page);
    let mode = m.k("fx.fonts");
    let cell = 13.0;
    let (ox, oy) = (24.0, 30.0);
    for (r, row) in GLYPH.iter().enumerate() {
        let b: Vec<bool> = row.chars().map(|c| c == '#').collect();
        for c in 0..7 {
            let ink = b.get(c).copied().unwrap_or(false);
            let left = c > 0 && b.get(c - 1).copied().unwrap_or(false);
            let right = b.get(c + 1).copied().unwrap_or(false);
            let col = if ink {
                Color32::from_rgb(0x15, 0x15, 0x15)
            } else if mode == "off" {
                page
            } else if left || right {
                if mode == "cleartype" {
                    if left {
                        Color32::from_rgb(0x70, 0xa0, 0xf0)
                    } else {
                        Color32::from_rgb(0xe8, 0x8a, 0x60)
                    }
                } else {
                    Color32::from_rgb(0xb0, 0xb0, 0xb0)
                }
            } else {
                page
            };
            d.fill(ox + c as f32 * cell, oy + r as f32 * cell, cell - 0.6, cell - 0.6, 0.0, col);
        }
    }
    d.text(ox + 45.0, 24.0, "Zoomed in", 7.0, Color32::from_rgb(0x55, 0x55, 0x55), Align2::CENTER_CENTER);
    let desc = match mode {
        "off" => "Hard, pixel edges",
        "standard" => "Grey edges",
        _ => "Coloured sub-pixel edges",
    };
    d.text(ox + 45.0, 160.0, desc, 7.0, Color32::from_rgb(0x33, 0x33, 0x33), Align2::CENTER_CENTER);
    // A sample at normal size, drawn plainly.
    d.text(140.0, 60.0, "The quick brown fox", 12.0, Color32::from_rgb(0x15, 0x15, 0x15), Align2::LEFT_CENTER);
    d.text(140.0, 80.0, "jumps over the lazy dog.", 12.0, Color32::from_rgb(0x15, 0x15, 0x15), Align2::LEFT_CENTER);
    d.text(140.0, 108.0, "Text in apps, menus and Explorer uses", 6.5, Color32::from_rgb(0x55, 0x55, 0x55), Align2::LEFT_CENTER);
    d.text(140.0, 118.0, "this smoothing.", 6.5, Color32::from_rgb(0x55, 0x55, 0x55), Align2::LEFT_CENTER);
}

// ---------------------------------------------------------------- animation

fn animation_scene(d: &D, m: &Mock, pics: &Pics, focus: &str) {
    wallpaper(d, m, pics);
    taskbar(d, m, 184.0, 16.0, "");
    let s = app_colours(m.apps_dark());
    match focus {
        "fx.dragfull" => {
            app_window(d, m, 30.0, 40.0, 110.0, 80.0, "Photos");
            if m.on("fx.dragfull", true) {
                app_window(d, m, 170.0, 60.0, 110.0, 80.0, "Photos");
                d.text(225.0, 150.0, "the whole window moves", 7.0, Color32::WHITE, Align2::CENTER_CENTER);
            } else {
                d.dashed(170.0, 60.0, 110.0, 80.0, Color32::WHITE);
                d.text(225.0, 150.0, "only an outline moves", 7.0, Color32::WHITE, Align2::CENTER_CENTER);
            }
            arrow(d, 215.0, 64.0, 1.2, Color32::WHITE, Color32::BLACK, false);
        }
        _ => {
            let on = if focus == "fx.minmax" { m.on("fx.minmax", true) } else { m.on("fx.animations", true) };
            app_window(d, m, 40.0, 20.0, 150.0, 110.0, "Mail");
            if on {
                for i in 1..4 {
                    let t = i as f32 / 4.0;
                    let (x, y, w, h) = (40.0 + t * 110.0, 20.0 + t * 150.0, 150.0 * (1.0 - t * 0.8), 110.0 * (1.0 - t * 0.8));
                    d.fill(x, y, w, h, 3.0, alpha(s.bg, 0.35 - t * 0.2));
                    d.stroke(x, y, w, h, 3.0, 0.6, alpha(s.fg, 0.3));
                }
                d.text(250.0, 60.0, "smooth", 9.0, Color32::WHITE, Align2::CENTER_CENTER);
                d.text(250.0, 74.0, "animation", 9.0, Color32::WHITE, Align2::CENTER_CENTER);
            } else {
                d.text(250.0, 60.0, "appears and", 9.0, Color32::WHITE, Align2::CENTER_CENTER);
                d.text(250.0, 74.0, "disappears at once", 9.0, Color32::WHITE, Align2::CENTER_CENTER);
            }
        }
    }
}

// ---------------------------------------------------------------- lock and sign-in

fn lock_scene(d: &D, m: &Mock, pics: &Pics) {
    picture(d.p, d.r(0.0, 0.0, 320.0, 200.0), pics.lock, m.k("lock.picture"), "fill");
    d.text(160.0, 50.0, "10:24", 38.0, Color32::WHITE, Align2::CENTER_CENTER);
    d.text(160.0, 76.0, "Monday, 21 December", 9.0, Color32::WHITE, Align2::CENTER_CENTER);
    if m.on("lock.facts", true) {
        d.fill(226.0, 10.0, 88.0, 26.0, 3.0, alpha(Color32::BLACK, 0.45));
        d.text(232.0, 18.0, "Like what you see?", 5.5, Color32::WHITE, Align2::LEFT_CENTER);
        d.text(232.0, 28.0, "Fun fact: …", 5.0, alpha(Color32::WHITE, 0.8), Align2::LEFT_CENTER);
    }
    if m.on("lock.toasts", true) {
        d.fill(8.0, 150.0, 120.0, 36.0, 4.0, alpha(Color32::from_rgb(0x20, 0x20, 0x20), 0.85));
        d.text(14.0, 160.0, "Mail", 6.0, Color32::WHITE, Align2::LEFT_CENTER);
        d.text(14.0, 172.0, "Sam: dinner at 8?", 5.5, alpha(Color32::WHITE, 0.85), Align2::LEFT_CENTER);
    }
    d.circle(300.0, 186.0, 4.0, alpha(Color32::WHITE, 0.8));
}

fn signin_scene(d: &D, m: &Mock, pics: &Pics) {
    let plain = m.k("lock.signin_picture") == "on";
    if plain {
        d.fill(0.0, 0.0, 320.0, 200.0, 0.0, mix(m.accent(), Color32::BLACK, 0.35));
    } else {
        picture(d.p, d.r(0.0, 0.0, 320.0, 200.0), pics.lock, m.k("lock.picture"), "fill");
        if m.k("lock.acrylic") != "on" {
            // Acrylic blur: a frosted layer.
            d.fill(0.0, 0.0, 320.0, 200.0, 0.0, alpha(Color32::from_rgb(0x30, 0x30, 0x38), 0.55));
            for i in 0..24 {
                let x = (hash(&i.to_string()) % 320) as f32;
                let y = (hash(&(i * 7).to_string()) % 200) as f32;
                d.circle(x, y, 20.0, alpha(Color32::WHITE, 0.03));
            }
        }
    }
    d.circle(160.0, 70.0, 22.0, Color32::from_rgb(0xc8, 0xc8, 0xd0));
    d.circle(160.0, 63.0, 8.0, Color32::from_rgb(0x8a, 0x8a, 0x95));
    d.text(160.0, 106.0, "Alex", 11.0, Color32::WHITE, Align2::CENTER_CENTER);
    d.fill(110.0, 120.0, 100.0, 14.0, 3.0, alpha(Color32::WHITE, 0.85));
    d.text(116.0, 127.0, "PIN", 6.5, Color32::from_rgb(0x55, 0x55, 0x55), Align2::LEFT_CENTER);
}
