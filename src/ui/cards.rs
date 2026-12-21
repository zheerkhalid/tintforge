//! Option cards, their controls, the big preview pane and search.

use super::app::{App, Page};
use super::preview::{self, Mock, Pics};
use super::theme::{pal, semibold, Icon};
use super::widgets;
use crate::engine;
use crate::model::{show_snap, takes_effect, Category, Kind, Risk, Setting};
use eframe::egui::{self, vec2, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};

pub fn category_page(app: &mut App, ui: &mut Ui, c: Category) {
    let p = pal(ui);
    widgets::page_header(ui, c.title(), c.blurb(), |_| {});
    let ids: Vec<usize> = (0..app.catalog.len()).filter(|&i| app.catalog[i].category == c).collect();
    let (ok, na): (Vec<usize>, Vec<usize>) = ids.into_iter().partition(|&i| engine::applies(&app.catalog[i], app.build));
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for i in ok {
            let s = app.catalog[i].clone();
            option_card(app, ui, &s);
            ui.add_space(10.0);
        }
        if !na.is_empty() {
            ui.add_space(6.0);
            egui::CollapsingHeader::new(RichText::new(format!("Not on this version of Windows ({})", na.len())).color(p.muted)).id_salt(("na", c.key())).show(ui, |ui| {
                for i in na {
                    let s = &app.catalog[i];
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.title).color(p.muted));
                        ui.label(RichText::new(format!("— {}", s.builds.describe())).size(12.0).color(p.faint));
                    });
                }
            });
        }
        ui.add_space(30.0);
    });
}

pub fn search_page(app: &mut App, ui: &mut Ui) {
    let p = pal(ui);
    let q = app.search.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let hits: Vec<usize> = (0..app.catalog.len()).filter(|&i| engine::applies(&app.catalog[i], app.build) && { let h = app.catalog[i].haystack(); words.iter().all(|w| h.contains(w)) }).collect();
    widgets::page_header(ui, &format!("Search: {}", app.search.trim()), &format!("{} option{} found", hits.len(), if hits.len() == 1 { "" } else { "s" }), |ui| {
        if widgets::button(ui, "Clear search").clicked() {
            app.search.clear();
        }
    });
    if hits.is_empty() {
        widgets::empty_state(ui, Icon::SEARCH, "Nothing matches", "Try another word, such as dark, taskbar, cursor or extension.");
        return;
    }
    if app.selected.is_none_or(|id| !hits.iter().any(|&i| app.catalog[i].id == id)) {
        app.selected = Some(app.catalog[hits[0]].id);
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let mut last = None;
        for i in hits {
            let s = app.catalog[i].clone();
            if last != Some(s.category) {
                widgets::section(ui, s.category.title());
                last = Some(s.category);
            }
            option_card(app, ui, &s);
            ui.add_space(10.0);
        }
        ui.label(RichText::new("").color(p.faint));
    });
}

fn risk_colour(ui: &Ui, r: Risk) -> Color32 {
    let p = pal(ui);
    match r {
        Risk::Low => p.ok,
        Risk::Medium => p.warn,
        Risk::High => p.danger,
    }
}

/// Small pictures of the "Now" and "After" states.
pub fn preview_pair(app: &mut App, ui: &mut Ui, s: &Setting, size: Vec2, vertical: bool) {
    let p = pal(ui);
    let now = app.mock_now();
    let cand = app.candidate(s);
    let after = cand.as_ref().map(|k| app.mock_staged().with(s.id, k));
    let after_label = match &cand {
        Some(k) => {
            let l = engine::label_for(s, k);
            if app.staged.get(s.id) == Some(k) {
                format!("After: {l}")
            } else {
                format!("If you pick: {l}")
            }
        }
        None => "Pick a picture to see it here".to_string(),
    };
    let now_label = format!("Now: {}", app.current.get(s.id).map(|c| c.label.clone()).unwrap_or_default());
    let staged = app.staged.contains_key(s.id);
    let mut draw = |ui: &mut Ui, mock: Option<&Mock>, label: &str, accent: bool| {
        ui.vertical(|ui| {
            ui.set_width(size.x);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            match mock {
                Some(m) => {
                    let wp = app.picture(ui.ctx(), m.k("desktop.wallpaper"));
                    let lk = app.picture(ui.ctx(), m.k("lock.picture"));
                    let pics = Pics { wallpaper: wp.as_ref(), lock: lk.as_ref() };
                    preview::draw(ui.painter(), rect, s.scene, m, &pics, s.id);
                }
                None => {
                    ui.painter().rect_filled(rect, 6.0, p.hover);
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, Icon::PICTURE.glyph(), egui::FontId::proportional(26.0), p.faint);
                }
            }
            ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(if accent { 2.0_f32 } else { 1.0 }, if accent { p.warn } else { p.border }), egui::StrokeKind::Outside);
            let short: String = if label.chars().count() > 44 { format!("{}…", label.chars().take(43).collect::<String>()) } else { label.to_string() };
            ui.label(RichText::new(short).size(11.5).color(if accent { p.text } else { p.muted }));
        });
    };
    if vertical {
        draw(ui, Some(&now), &now_label, false);
        ui.add_space(6.0);
        draw(ui, after.as_ref(), &after_label, staged);
    } else {
        ui.horizontal_top(|ui| {
            draw(ui, Some(&now), &now_label, false);
            ui.add_space(4.0);
            draw(ui, after.as_ref(), &after_label, staged);
        });
    }
}

/// The controls that pick a value for an option. They stage; nothing is applied here.
pub fn controls(app: &mut App, ui: &mut Ui, s: &Setting) {
    let p = pal(ui);
    let cur = app.current_key(s.id);
    let staged = app.staged.get(s.id).cloned();
    match &s.kind {
        Kind::Choices(_) => {
            let choices: Vec<(String, String)> = engine::choices_for(s, app.build).into_iter().map(|c| (c.key.clone(), c.label.clone())).collect();
            let total: usize = choices.iter().map(|c| c.1.len()).sum();
            if choices.len() <= 6 && total <= 72 {
                let labels: Vec<String> = choices.iter().map(|c| c.1.clone()).collect();
                let sel = choices.iter().position(|c| Some(&c.0) == cur.as_ref());
                let st = staged.as_ref().and_then(|k| choices.iter().position(|c| &c.0 == k));
                let (clicked, hovered) = widgets::segmented(ui, &labels, sel, st, true);
                if let Some(i) = hovered {
                    app.hover_next = Some((s.id, choices[i].0.clone()));
                }
                if let Some(i) = clicked {
                    app.stage(s.id, &choices[i].0);
                    app.selected = Some(s.id);
                }
            } else {
                let shown = staged.clone().or(cur.clone()).map(|k| engine::label_for(s, &k)).unwrap_or_else(|| "Set another way".into());
                egui::ComboBox::from_id_salt(("combo", s.id)).selected_text(shown).width(280.0).show_ui(ui, |ui| {
                    for (k, l) in &choices {
                        let mark = if Some(k) == cur.as_ref() { format!("{l}   (now)") } else { l.clone() };
                        let r = ui.selectable_label(staged.as_ref() == Some(k) || (staged.is_none() && cur.as_ref() == Some(k)), mark);
                        if r.hovered() {
                            app.hover_next = Some((s.id, k.clone()));
                        }
                        if r.clicked() {
                            app.stage(s.id, k);
                            app.selected = Some(s.id);
                        }
                    }
                });
            }
        }
        Kind::Accent => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                for (hex, name) in crate::accent::PRESETS {
                    let c = crate::accent::parse(hex).unwrap_or([0, 0, 0]);
                    let col = Color32::from_rgb(c[0], c[1], c[2]);
                    let (rect, r) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                    ui.painter().rect_filled(rect.shrink(2.0), 5.0, col);
                    let is_cur = cur.as_deref() == Some(hex);
                    let is_st = staged.as_deref() == Some(hex);
                    if is_st {
                        ui.painter().rect_stroke(rect, 6.0, Stroke::new(2.0_f32, p.warn), egui::StrokeKind::Inside);
                    } else if is_cur {
                        ui.painter().rect_stroke(rect, 6.0, Stroke::new(2.0_f32, p.text), egui::StrokeKind::Inside);
                    }
                    let r = r.on_hover_text(if is_cur { format!("{name} (now)") } else { name.to_string() });
                    if r.hovered() {
                        app.hover_next = Some((s.id, hex.to_string()));
                    }
                    if r.clicked() {
                        app.stage(s.id, hex);
                        app.selected = Some(s.id);
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let auto = widgets::chip(ui, "Automatic (from the wallpaper)", staged.as_deref() == Some("auto") || (staged.is_none() && cur.as_deref() == Some("auto")), None);
                if auto.hovered() {
                    app.hover_next = Some((s.id, "auto".into()));
                }
                if auto.clicked() {
                    app.stage(s.id, "auto");
                }
                ui.label(RichText::new("Custom:").color(p.muted));
                egui::color_picker::color_edit_button_srgb(ui, &mut app.custom_colour);
                let hex = crate::accent::hex(app.custom_colour);
                let r = widgets::button(ui, "Use this colour");
                if r.hovered() {
                    app.hover_next = Some((s.id, hex.clone()));
                }
                if r.clicked() {
                    app.stage(s.id, &hex);
                    app.selected = Some(s.id);
                }
            });
        }
        Kind::Wallpaper | Kind::LockImage => {
            ui.horizontal_wrapped(|ui| {
                let shown = staged.clone().or(cur.clone()).filter(|k| !k.is_empty()).map(|k| engine::file_name(&k)).unwrap_or_else(|| "No picture".into());
                ui.label(RichText::new(Icon::PICTURE.with(&shown)).color(p.muted));
                let r = ui.add_enabled(!app.demo, egui::Button::new("Choose a picture…").corner_radius(8)).on_disabled_hover_text("Demo: no files are opened");
                if r.clicked() {
                    if let Some(f) = rfd::FileDialog::new().set_title("Choose a picture").add_filter("Pictures", &engine::PICTURE_EXTENSIONS).pick_file() {
                        app.stage(s.id, &f.to_string_lossy());
                        app.selected = Some(s.id);
                    }
                }
                if !app.demo {
                    let builtin = app.winpics.get_or_insert_with(windows_pictures).clone();
                    if !builtin.is_empty() {
                        egui::ComboBox::from_id_salt(("winpics", s.id)).selected_text("Windows pictures").width(170.0).show_ui(ui, |ui| {
                            for path in builtin {
                                let r = ui.selectable_label(staged.as_deref() == Some(path.as_str()), engine::file_name(&path));
                                if r.hovered() {
                                    app.hover_next = Some((s.id, path.clone()));
                                }
                                if r.clicked() {
                                    app.stage(s.id, &path);
                                }
                            }
                        });
                    }
                }
            });
        }
        Kind::Schedule => {
            let on_now = cur.as_deref().is_some_and(|k| k != "off");
            let want_on = staged.as_deref().map(|k| k != "off").unwrap_or(on_now);
            let labels = vec!["Off".to_string(), "On".to_string()];
            let (clicked, hovered) = widgets::segmented(ui, &labels, Some(on_now as usize), staged.as_ref().map(|k| (k != "off") as usize), true);
            let key_on = crate::schedule::key(app.sched.0, app.sched.1);
            if let Some(i) = hovered {
                app.hover_next = Some((s.id, if i == 1 { key_on.clone() } else { "off".into() }));
            }
            if let Some(i) = clicked {
                app.stage(s.id, if i == 1 { &key_on } else { "off" });
            }
            if want_on {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("☀ Light from");
                    changed |= time_edit(ui, "light", &mut app.sched.0);
                    ui.add_space(10.0);
                    ui.label("☾ Dark from");
                    changed |= time_edit(ui, "dark", &mut app.sched.1);
                });
                if changed {
                    let k = crate::schedule::key(app.sched.0, app.sched.1);
                    app.stage(s.id, &k);
                }
            }
        }
    }
}

fn time_edit(ui: &mut Ui, id: &str, v: &mut u32) -> bool {
    let mut h = *v / 60;
    let mut m = *v % 60;
    let mut changed = false;
    ui.spacing_mut().item_spacing.x = 2.0;
    changed |= ui.add(egui::DragValue::new(&mut h).range(0..=23).custom_formatter(|n, _| format!("{:02}", n as u32))).changed();
    ui.label(":");
    egui::ComboBox::from_id_salt(("min", id)).selected_text(format!("{m:02}")).width(48.0).show_ui(ui, |ui| {
        for opt in [0, 15, 30, 45] {
            if ui.selectable_value(&mut m, opt, format!("{opt:02}")).changed() {
                changed = true;
            }
        }
    });
    ui.spacing_mut().item_spacing.x = 8.0;
    if changed {
        *v = h * 60 + m;
    }
    changed
}

/// Pictures that come with Windows (read only, for the quick list).
fn windows_pictures() -> Vec<String> {
    let base = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join(r"Web\Wallpaper");
    let mut out = Vec::new();
    if let Ok(dirs) = std::fs::read_dir(base) {
        for d in dirs.flatten() {
            if let Ok(files) = std::fs::read_dir(d.path()) {
                for f in files.flatten() {
                    let s = f.path().to_string_lossy().into_owned();
                    if engine::is_picture(&s) {
                        out.push(s);
                    }
                }
            }
        }
    }
    out.sort();
    out.truncate(30);
    out
}

fn badge_list(app: &App, ui: &Ui, s: &Setting) -> Vec<(&'static str, Color32)> {
    let p = pal(ui);
    let mut out = Vec::new();
    if s.risk != Risk::Low {
        out.push((s.risk.label(), risk_colour(ui, s.risk)));
    }
    if s.needs_admin() {
        out.push(("Needs administrator", p.info));
    }
    if s.refresh.contains(&crate::model::Refresh::Explorer) {
        out.push(("Explorer restart", p.faint));
    }
    if s.refresh.contains(&crate::model::Refresh::SignOut) {
        out.push(("Sign out", p.faint));
    }
    if app.journal.is_changed(s.id) {
        out.push(("Changed by TintForge", p.accent));
    }
    out
}

fn badges(app: &App, ui: &mut Ui, s: &Setting) {
    for (t, c) in badge_list(app, ui, s) {
        widgets::badge(ui, t, c);
    }
}

/// A title with its badges, which go under the title when they do not fit.
fn title_row(app: &App, ui: &mut Ui, s: &Setting, size: f32, width: f32) {
    let list = badge_list(app, ui, s);
    let measure = |ui: &Ui, t: &str, font: egui::FontId| ui.fonts(|f| f.layout_no_wrap(t.to_string(), font, Color32::WHITE).size().x);
    let title_w = measure(ui, s.title, semibold(size));
    let badges_w: f32 = list.iter().map(|(t, _)| measure(ui, t, egui::FontId::proportional(11.5)) + 24.0).sum();
    let fits = title_w + badges_w + 8.0 <= width;
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(RichText::new(s.title).font(semibold(size))).wrap());
        if fits {
            for (t, c) in &list {
                widgets::badge(ui, t, *c);
            }
        }
    });
    if !fits && !list.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for (t, c) in &list {
                widgets::badge(ui, t, *c);
            }
        });
    }
}

pub fn option_card(app: &mut App, ui: &mut Ui, s: &Setting) {
    let p = pal(ui);
    let selected = app.selected == Some(s.id);
    let staged = app.staged.get(s.id).cloned();
    let stroke = if staged.is_some() {
        Stroke::new(1.5_f32, p.warn)
    } else if selected {
        Stroke::new(1.5_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    // The whole card is clickable (it selects the option for the detail pane),
    // but it must sit BEHIND its buttons. A `ui.interact` over the card's rect
    // after the contents registers it on top, and egui gives a click to the
    // top-most widget, so every choice button and "Details" lost its clicks
    // (TintForge 1.0.0). `UiBuilder::sense` registers the card first instead.
    let card = ui.scope_builder(egui::UiBuilder::new().id_salt(("card", s.id)).sense(Sense::click()), |ui| {
        option_card_frame(app, ui, s, stroke, selected, staged)
    });
    if card.response.clicked() {
        app.selected = Some(s.id);
    }
}

fn option_card_frame(app: &mut App, ui: &mut Ui, s: &Setting, stroke: Stroke, selected: bool, staged: Option<String>) {
    let p = pal(ui);
    Frame::new().fill(p.card).stroke(stroke).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let wide = ui.available_width() > 640.0 && app.prefs.card_previews;
        ui.horizontal_top(|ui| {
            let text_w = if wide { ui.available_width() - 2.0 * 150.0 - 36.0 } else { ui.available_width() };
            ui.vertical(|ui| {
                ui.set_width(text_w);
                title_row(app, ui, s, 15.5, text_w);
                ui.add(egui::Label::new(RichText::new(s.desc).color(p.muted)).wrap());
                ui.add_space(4.0);
                controls(app, ui, s);
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    let now = app.current.get(s.id).map(|c| c.label.clone()).unwrap_or_default();
                    ui.label(RichText::new(format!("Now: {now}")).size(12.0).color(p.faint));
                    if let Some(k) = &staged {
                        ui.label(RichText::new(format!("→ staged: {}", engine::label_for(s, k))).size(12.0).color(p.warn));
                        if ui.small_button("Unstage").clicked() {
                            app.unstage(s.id);
                        }
                    }
                    if app.journal.is_changed(s.id) && ui.small_button(Icon::UNDO.with("Undo")).on_hover_text("Put back the value it had before TintForge changed it (right away)").clicked() {
                        let ids = app.journal.ids_of_setting(s.id);
                        app.undo_ids(ui.ctx(), &ids, "undone");
                    }
                    if !selected && ui.small_button("Details ›").clicked() {
                        app.selected = Some(s.id);
                    }
                });
            });
            if wide {
                ui.add_space(8.0);
                preview_pair(app, ui, s, vec2(150.0, 94.0), false);
            }
        });
    });
}

/// The right-hand pane: big previews and exactly what an option changes.
pub fn detail_panel(app: &mut App, ctx: &egui::Context) {
    let Some(id) = app.selected else { return };
    let Some(s) = app.setting(id).cloned() else { return };
    let p = super::theme::pal_ctx(ctx);
    egui::SidePanel::right("detail").exact_width(452.0).resizable(false).frame(Frame::new().fill(p.rail).inner_margin(Margin::same(16))).show(ctx, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new(s.category.title().to_uppercase()).font(semibold(11.0)).color(p.faint));
            ui.label(RichText::new(s.title).font(semibold(19.0)));
            ui.horizontal_wrapped(|ui| {
                widgets::badge(ui, s.risk.label(), risk_colour(ui, s.risk));
                badges(app, ui, &s);
            });
            ui.add_space(6.0);
            preview_pair(app, ui, &s, vec2(418.0, 261.0), true);
            ui.add_space(8.0);
            ui.add(egui::Label::new(s.desc).wrap());
            ui.add_space(6.0);
            controls(app, ui, &s);
            if !s.note.is_empty() {
                ui.add_space(6.0);
                widgets::note(ui, Icon::INFO, if s.risk == Risk::Low { p.info } else { p.warn }, s.note);
            }
            ui.add_space(10.0);
            widgets::section(ui, "What it changes");
            let cand = app.candidate(&s);
            match cand.as_ref().map(|k| app.detail_plan(&s, k)) {
                Some(Ok(changes)) if !changes.is_empty() => {
                    for c in &changes {
                        Frame::new().fill(p.hover).corner_radius(8).inner_margin(Margin::same(8)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(egui::Label::new(RichText::new(c.target.describe()).monospace().size(12.0)).wrap());
                            ui.label(RichText::new(format!("− {}", show_snap(&c.before))).monospace().size(12.0).color(p.danger));
                            ui.label(RichText::new(format!("+ {}", show_snap(&c.after))).monospace().size(12.0).color(p.ok));
                        });
                        ui.add_space(4.0);
                    }
                }
                Some(Ok(_)) => {
                    ui.label(RichText::new("Already set that way: nothing would change.").color(p.muted));
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(p.danger));
                }
                None => {
                    // No candidate: list what the option reads.
                    if let Some(cur) = app.current.get(s.id) {
                        for (t, v) in &cur.raw {
                            ui.label(RichText::new(format!("{}  =  {}", t.describe(), show_snap(v))).monospace().size(12.0));
                        }
                    }
                }
            }
            ui.add_space(6.0);
            widgets::label_row(ui, "Takes effect", |ui| {
                ui.label(takes_effect(&s.refresh));
            });
            let auto: Vec<&str> = s
                .refresh
                .iter()
                .filter_map(|r| match r {
                    crate::model::Refresh::Theme => Some("WM_SETTINGCHANGE \"ImmersiveColorSet\""),
                    crate::model::Refresh::Tray => Some("WM_SETTINGCHANGE \"TraySettings\""),
                    crate::model::Refresh::Shell => Some("SHChangeNotify + WM_SETTINGCHANGE"),
                    crate::model::Refresh::Cursors => Some("SPI_SETCURSORS (reload pointers)"),
                    crate::model::Refresh::Wallpaper => Some("SPI_SETDESKWALLPAPER again"),
                    crate::model::Refresh::Policy => Some("WM_SETTINGCHANGE \"Policy\""),
                    _ => None,
                })
                .collect();
            if !auto.is_empty() {
                widgets::label_row(ui, "Tells Windows", |ui| {
                    ui.label(RichText::new(auto.join(", ")).size(12.5).color(p.muted));
                });
            }
            widgets::label_row(ui, "Windows default", |ui| {
                ui.label(if s.default.is_empty() { "—".to_string() } else { engine::label_for(&s, &s.default) });
            });
            widgets::label_row(ui, "Works on", |ui| {
                ui.label(if s.builds == crate::model::Builds::ANY { "Windows 10 and 11".to_string() } else { s.builds.describe() });
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let cur = app.current_key(s.id);
                if !s.default.is_empty() && cur.as_deref() != Some(s.default.as_str()) && app.staged.get(s.id) != Some(&s.default) && widgets::button(ui, "Stage the Windows default").clicked() {
                    let d = s.default.clone();
                    app.stage(s.id, &d);
                }
                if app.staged.contains_key(s.id) {
                    if widgets::button(ui, "Unstage").clicked() {
                        app.unstage(s.id);
                    }
                    if widgets::primary_button(ui, &Icon::REVIEW.with("Review changes"), true).clicked() {
                        app.page = Page::Review;
                    }
                }
                if app.journal.is_changed(s.id) && widgets::button(ui, &Icon::UNDO.with("Undo TintForge's change")).clicked() {
                    let ids = app.journal.ids_of_setting(s.id);
                    app.undo_ids(ui.ctx(), &ids, "undone");
                }
            });
            if let Some(e) = app.current.get(s.id).and_then(|c| c.error.clone()) {
                ui.add_space(6.0);
                widgets::note(ui, Icon::WARNING, p.danger, &format!("Could not read the current value: {e}"));
            }
            let _ = Layout::left_to_right(Align::Center);
        });
    });
}
