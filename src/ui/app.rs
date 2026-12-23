//! The TintForge window: state, the side rail, pages, toasts, dialogs and screenshots.

use super::preview::Mock;
use super::theme::{self, pal_ctx, semibold, Icon};
use super::widgets;
use crate::backend::System;
use crate::engine::{self, Change, Current};
use crate::journal::Journal;
use crate::model::{Category, Kind, Refresh, Setting};
use crate::prefs::{Prefs, ThemeChoice};
use eframe::egui::{self, vec2, Align, Color32, Frame, Layout, Margin, RichText, Sense, TextureHandle};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[derive(Default, Clone)]
pub struct Options {
    pub demo: bool,
    pub light: bool,
    pub screenshot: Option<PathBuf>,
    pub view: Option<String>,
    /// Developer flag `--sandbox-root`: read and write only below
    /// HKCU\Software\TintForgeTest\..., keep no history or settings.
    pub sandbox_root: Option<String>,
    /// Developer flag `--build`: the Windows build the sandbox pretends to be.
    pub build: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Cat(Category),
    Review,
    History,
    Profiles,
    Settings,
}

pub enum Dialog {
    RestoreAll,
    RestartExplorer,
    Message { title: String, text: String },
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub until: f64,
}

struct Shot {
    path: PathBuf,
    frames: u32,
}

pub struct App {
    pub sys: Box<dyn System>,
    pub demo: bool,
    /// Running against a sandbox registry key (`--sandbox-root`): nothing is saved.
    pub sandboxed: bool,
    pub build: u32,
    /// The PC is in the Windows Insider Program (only shown in the side rail).
    pub insider: bool,
    pub catalog: Vec<Setting>,
    pub current: HashMap<&'static str, Current>,
    /// Option id -> choice key waiting in "Review changes".
    pub staged: BTreeMap<String, String>,
    /// Planned changes for each staged option (recomputed when staging changes).
    pub plans: BTreeMap<String, Result<Vec<Change>, String>>,
    pub page: Page,
    pub selected: Option<&'static str>,
    pub search: String,
    pub journal: Journal,
    pub prefs: Prefs,
    pub toasts: Vec<Toast>,
    /// Things the user still has to do after an apply (Explorer restart, sign-out).
    pub banner: Vec<Refresh>,
    pub dialog: Option<Dialog>,
    /// Pictures loaded for previews (path -> texture, None when it could not be read).
    pub pics: HashMap<String, Option<TextureHandle>>,
    /// The choice under the pointer (option id, key): previews show it live.
    pub hover: Option<(&'static str, String)>,
    pub hover_next: Option<(&'static str, String)>,
    /// Times being edited for the light/dark schedule (minutes).
    pub sched: (u32, u32),
    pub custom_colour: [u8; 3],
    /// The plan shown in the detail pane, for (option id, key); cleared when values are read again.
    pub detail_cache: Option<((String, String), Result<Vec<Change>, String>)>,
    /// Pictures that come with Windows (listed once).
    pub winpics: Option<Vec<String>>,
    pub screenshot_mode: bool,
    shot: Option<Shot>,
    hwnd: Option<isize>,
    pending_view: Option<String>,
}

/// Staged choices on their way to the window started as administrator.
const CARRIED: &str = "staged.json";

impl App {
    pub fn new(cc: &eframe::CreationContext, options: Options) -> Result<App, String> {
        if options.screenshot.is_none() {
            theme::set_high_contrast(crate::winapi::high_contrast());
        }
        let mut toasts = Vec::new();
        let (sys, journal, prefs): (Box<dyn System>, Journal, Prefs) = if options.demo {
            let mut m = crate::demo::system();
            m.build = options.build.unwrap_or(m.build);
            (Box::new(m), crate::demo::journal(), Prefs { card_previews: true, ..Default::default() })
        } else if let Some(root) = &options.sandbox_root {
            let build = options.build.unwrap_or_else(crate::winapi::windows_build);
            (Box::new(crate::registry::RegistrySystem::sandbox(root, build)?), Journal::default(), Prefs::default())
        } else {
            let (journal, note) = Journal::open(&crate::paths::data_dir());
            if let Some(text) = note {
                toasts.push(Toast { text, error: true, until: f64::MAX });
            }
            (Box::new(crate::registry::RegistrySystem::live()), journal, Prefs::load(&crate::paths::settings_file()))
        };
        let live = !options.demo && options.sandbox_root.is_none();
        let mut app = App::with_system(&cc.egui_ctx, sys, journal, prefs, options);
        app.hwnd = window_handle(cc);
        app.insider = live && crate::winapi::is_insider();
        app.toasts.extend(toasts);
        if live {
            app.take_carried(&crate::paths::data_dir());
        }
        Ok(app)
    }

    /// The window state over any system (the demo, a sandbox, the real PC).
    /// Also used by the UI tests, which drive it with synthetic input.
    pub fn with_system(ctx: &egui::Context, sys: Box<dyn System>, journal: Journal, mut prefs: Prefs, options: Options) -> App {
        theme::install(ctx);
        let hwnd = None;
        let toasts = Vec::new();
        if options.light {
            prefs.theme = ThemeChoice::Light;
        } else if options.screenshot.is_some() {
            prefs.theme = ThemeChoice::Dark;
        }
        theme::apply_choice(ctx, prefs.theme);
        let build = sys.build();
        let catalog = crate::catalog::build(sys.as_ref());
        let mut app = App {
            sys,
            demo: options.demo,
            sandboxed: options.sandbox_root.is_some(),
            build,
            insider: false,
            catalog,
            current: HashMap::new(),
            staged: BTreeMap::new(),
            plans: BTreeMap::new(),
            page: Page::Cat(Category::Theme),
            selected: None,
            search: String::new(),
            journal,
            prefs,
            toasts,
            banner: Vec::new(),
            dialog: None,
            pics: HashMap::new(),
            hover: None,
            hover_next: None,
            sched: (7 * 60, 19 * 60),
            custom_colour: [0x2d, 0xd4, 0xbf],
            detail_cache: None,
            winpics: None,
            screenshot_mode: options.screenshot.is_some(),
            shot: options.screenshot.clone().map(|path| Shot { path, frames: 0 }),
            hwnd,
            pending_view: options.view.clone(),
        };
        app.read_current();
        if let Some(k) = app.current.get("theme.schedule").and_then(|c| c.key.clone()) {
            if let Some(t) = crate::schedule::parse(&k) {
                app.sched = t;
            }
        }
        app.selected = app.first_in(Category::Theme);
        app
    }

    /// Fonts and colours on another egui context (the UI tests' own).
    pub fn install_style(&self, ctx: &egui::Context) {
        theme::install(ctx);
        theme::apply_choice(ctx, self.prefs.theme);
    }

    /// Reads every option from Windows (or the demo).
    pub fn read_current(&mut self) {
        self.current = self.catalog.iter().map(|s| (s.id, engine::current(self.sys.as_ref(), s))).collect();
        self.detail_cache = None;
        self.replan();
    }

    /// The changes an option's candidate would make (cached for the detail pane).
    pub fn detail_plan(&mut self, s: &Setting, key: &str) -> Result<Vec<Change>, String> {
        let k = (s.id.to_string(), key.to_string());
        if let Some((ck, plan)) = &self.detail_cache {
            if *ck == k {
                return plan.clone();
            }
        }
        let plan = engine::plan(self.sys.as_ref(), s, key);
        self.detail_cache = Some((k, plan.clone()));
        plan
    }

    pub fn replan(&mut self) {
        self.plans = self
            .staged
            .iter()
            .filter_map(|(id, key)| {
                let s = self.catalog.iter().find(|s| s.id == id)?;
                Some((id.clone(), engine::plan(self.sys.as_ref(), s, key)))
            })
            .collect();
    }

    pub fn first_in(&self, c: Category) -> Option<&'static str> {
        self.catalog.iter().find(|s| s.category == c && engine::applies(s, self.build)).map(|s| s.id)
    }

    pub fn setting(&self, id: &str) -> Option<&Setting> {
        self.catalog.iter().find(|s| s.id == id)
    }

    pub fn current_key(&self, id: &str) -> Option<String> {
        self.current.get(id).and_then(|c| c.key.clone())
    }

    /// Stages a choice; picking the current value again un-stages it.
    pub fn stage(&mut self, id: &str, key: &str) {
        // The detail pane shows the option that was just used.
        if matches!(self.page, Page::Cat(_)) {
            if let Some(s) = self.catalog.iter().find(|s| s.id == id) {
                self.selected = Some(s.id);
            }
        }
        if self.current_key(id).as_deref() == Some(key) {
            self.staged.remove(id);
        } else {
            self.staged.insert(id.to_string(), key.to_string());
        }
        self.replan();
    }

    pub fn unstage(&mut self, id: &str) {
        self.staged.remove(id);
        self.replan();
    }

    /// Option keys as they are now.
    pub fn now_keys(&self) -> HashMap<String, String> {
        self.catalog.iter().map(|s| (s.id.to_string(), self.current_key(s.id).unwrap_or_default())).collect()
    }

    pub fn mock_now(&self) -> Mock {
        Mock::new(self.now_keys(), self.build)
    }

    /// Now, with everything staged.
    pub fn mock_staged(&self) -> Mock {
        let mut keys = self.now_keys();
        for (id, k) in &self.staged {
            keys.insert(id.clone(), k.clone());
        }
        Mock::new(keys, self.build)
    }

    /// The choice an option's "After" preview shows: the one under the
    /// pointer, else the staged one, else the next choice.
    pub fn candidate(&self, s: &Setting) -> Option<String> {
        if let Some((id, k)) = &self.hover {
            if *id == s.id {
                return Some(k.clone());
            }
        }
        if let Some(k) = self.staged.get(s.id) {
            return Some(k.clone());
        }
        let cur = self.current_key(s.id);
        match &s.kind {
            Kind::Choices(_) => engine::choices_for(s, self.build).into_iter().map(|c| c.key.clone()).find(|k| Some(k) != cur.as_ref()),
            Kind::Accent => crate::accent::PRESETS.iter().map(|(h, _)| h.to_string()).find(|h| Some(h) != cur.as_ref()),
            Kind::Schedule => Some(if cur.as_deref() == Some("off") || cur.is_none() { crate::schedule::key(self.sched.0, self.sched.1) } else { "off".into() }),
            Kind::Wallpaper | Kind::LockImage => None,
        }
    }

    pub fn toast(&mut self, ctx: &egui::Context, text: impl Into<String>, error: bool) {
        let now = ctx.input(|i| i.time);
        self.toasts.push(Toast { text: text.into(), error, until: now + if error { 8.0 } else { 4.0 } });
    }

    /// Another TintForge window may have added to the history since it was
    /// read here: go on from the file, not from the older copy.
    fn reload_journal(&mut self) {
        if self.demo || self.sandboxed || !Journal::path(&crate::paths::data_dir()).is_file() {
            return;
        }
        if let Ok(j) = Journal::load(&crate::paths::data_dir()) {
            self.journal = j;
        }
    }

    /// Keeps the staged choices for the window started as administrator.
    pub fn carry_staged(&self, dir: &std::path::Path) {
        if self.staged.is_empty() {
            return;
        }
        if let Ok(text) = serde_json::to_vec(&self.staged) {
            let _ = crate::paths::write_atomic(&dir.join(CARRIED), &text);
        }
    }

    /// Picks up what the window before the restart had staged (once, and only
    /// when it was just now).
    pub fn take_carried(&mut self, dir: &std::path::Path) {
        let path = dir.join(CARRIED);
        let fresh = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() < 300);
        let text = std::fs::read(&path);
        let _ = std::fs::remove_file(&path);
        let Some(staged) = text.ok().filter(|_| fresh).and_then(|t| serde_json::from_slice::<BTreeMap<String, String>>(&t).ok()) else { return };
        for (id, key) in staged {
            if self.setting(&id).is_some_and(|s| engine::writes_for(s, &key, self.build).is_ok()) {
                self.stage(&id, &key);
            }
        }
        if !self.staged.is_empty() {
            self.page = Page::Review;
        }
    }

    pub fn save_journal(&mut self) {
        if self.demo || self.sandboxed {
            return;
        }
        if let Err(e) = self.journal.save(&crate::paths::data_dir()) {
            self.toasts.push(Toast { text: format!("The history could not be saved: {e}"), error: true, until: f64::MAX });
        }
    }

    pub fn save_prefs(&mut self) {
        if !self.demo && !self.sandboxed && !self.screenshot_mode {
            let _ = self.prefs.save(&crate::paths::settings_file());
        }
    }

    /// A texture for a picture file (loaded once, scaled down).
    pub fn picture(&mut self, ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
        if path.is_empty() || self.demo {
            return None;
        }
        if let Some(t) = self.pics.get(path) {
            return t.clone();
        }
        let tex = image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok()).map(|img| {
            let img = img.thumbnail(640, 400).into_rgba8();
            let (w, h) = img.dimensions();
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
            ctx.load_texture(format!("pic:{path}"), ci, egui::TextureOptions::LINEAR)
        });
        self.pics.insert(path.to_string(), tex.clone());
        tex
    }

    /// Applies everything staged.
    pub fn apply_staged(&mut self, ctx: &egui::Context) {
        if self.demo {
            self.toast(ctx, "Demo: nothing is changed on this PC.", false);
            return;
        }
        self.reload_journal();
        let mut changes = Vec::new();
        let mut problems = 0;
        for (id, plan) in &self.plans {
            match plan {
                Ok(c) => changes.extend(c.iter().cloned()),
                Err(e) => {
                    problems += 1;
                    let t = self.setting(id).map(|s| s.title).unwrap_or("");
                    self.toasts.push(Toast { text: format!("{t}: {e}"), error: true, until: ctx.input(|i| i.time) + 8.0 });
                }
            }
        }
        if changes.is_empty() && problems > 0 {
            // The reasons are shown; the choices stay in Review.
            return;
        }
        if changes.is_empty() {
            self.staged.clear();
            self.replan();
            self.toast(ctx, "Nothing to change: everything is already that way.", false);
            return;
        }
        let n = changes.iter().map(|c| c.setting.as_str()).collect::<std::collections::BTreeSet<_>>().len();
        let label = format!("Applied {n} change{}", if n == 1 { "" } else { "s" });
        let mut done = crate::ops::apply(self.sys.as_mut(), &self.catalog, &mut self.journal, &changes, &label);
        done.join(self.follow_schedule(&done));
        self.save_journal();
        self.after_done(ctx, &done, "applied");
        // Keep the options whose changes failed staged, so they can be retried or dropped.
        let failed: Vec<String> = done.outcomes.iter().filter(|o| o.error.is_some()).map(|o| o.change.setting.clone()).collect();
        let unplanned: Vec<String> = self.plans.iter().filter(|(_, p)| p.is_err()).map(|(id, _)| id.clone()).collect();
        self.staged.retain(|id, _| failed.contains(id) || unplanned.contains(id));
        self.read_current();
        if self.staged.is_empty() && self.page == Page::Review {
            self.page = self.selected.and_then(|id| self.setting(id)).map(|s| Page::Cat(s.category)).unwrap_or(Page::History);
        }
    }

    /// A schedule just switched on changes the look only at its next time:
    /// put the look for this time of day in place now (in History as well).
    fn follow_schedule(&mut self, done: &crate::ops::Done) -> crate::ops::Done {
        let on = done.outcomes.iter().find(|o| o.error.is_none() && o.change.setting == "theme.schedule").and_then(|o| crate::schedule::parse(&o.change.to_key));
        let Some((light, dark)) = on else { return Default::default() };
        let look = if crate::schedule::light_now(light, dark, crate::winapi::local_minutes()) { "light" } else { "dark" };
        let wanted = ["theme.apps", "theme.system"].map(|id| (id.to_string(), look.to_string()));
        let (changes, _) = engine::plan_many(self.sys.as_ref(), &self.catalog, &wanted);
        crate::ops::apply(self.sys.as_mut(), &self.catalog, &mut self.journal, &changes, &format!("Schedule switched on: {look} now"))
    }

    pub fn undo_ids(&mut self, ctx: &egui::Context, ids: &[u64], what: &str) {
        if self.demo {
            self.toast(ctx, "Demo: nothing is changed on this PC.", false);
            return;
        }
        self.reload_journal();
        let done = crate::ops::undo(self.sys.as_mut(), &self.catalog, &mut self.journal, ids);
        self.save_journal();
        self.after_done(ctx, &done, what);
        self.read_current();
    }

    fn after_done(&mut self, ctx: &egui::Context, done: &crate::ops::Done, verb: &str) {
        let errors = done.errors();
        let ok = done.ok();
        if errors.is_empty() && done.outcomes.is_empty() {
            // Only an undo gets here: later changes had replaced the value.
            self.toast(ctx, "Nothing to put back: later changes replaced these values. The entries are closed.", false);
        } else if errors.is_empty() {
            self.toast(ctx, format!("{ok} value{} {verb}. The old values are saved in History.", if ok == 1 { "" } else { "s" }), false);
        } else {
            self.dialog = Some(Dialog::Message { title: format!("{} of {} changes did not work", errors.len(), done.outcomes.len()), text: errors.join("\n\n") });
        }
        for e in &done.refresh_errors {
            self.toast(ctx, e.clone(), true);
        }
        for r in &done.manual {
            if !self.banner.contains(r) {
                self.banner.push(*r);
            }
        }
    }

    pub fn restart_explorer(&mut self, ctx: &egui::Context) {
        if self.demo || self.sandboxed {
            self.toast(ctx, "Demo: Explorer is not restarted.", false);
            return;
        }
        match crate::winapi::restart_explorer() {
            Ok(()) => {
                self.banner.retain(|r| *r != Refresh::Explorer);
                self.toast(ctx, "Explorer restarted.", false);
            }
            Err(e) => self.toast(ctx, e, true),
        }
    }

    // ------------------------------------------------------------ layout

    fn rail(&mut self, ctx: &egui::Context) {
        let p = pal_ctx(ctx);
        egui::SidePanel::left("rail").exact_width(236.0).resizable(false).frame(Frame::new().fill(p.rail).inner_margin(Margin::symmetric(12, 14))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let logo = super::logo_texture(ctx);
                ui.add(egui::Image::new(&logo).fit_to_exact_size(vec2(30.0, 30.0)));
                ui.label(RichText::new("TintForge").font(semibold(19.0)));
                if self.demo {
                    widgets::badge(ui, "Demo", p.warn);
                }
            });
            ui.add_space(10.0);
            let r = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(widgets::hint_text(ui, Icon::SEARCH.with("Search options"))).desired_width(f32::INFINITY).margin(vec2(8.0, 6.0)));
            if r.changed() && !self.search.is_empty() && matches!(self.page, Page::Review | Page::History | Page::Profiles | Page::Settings) {
                self.page = Page::Cat(Category::Theme);
            }
            if r.changed() && self.search.trim().is_empty() {
                // Back from the results: the page of the option in the detail pane.
                if let (Page::Cat(_), Some(c)) = (self.page, self.selected.and_then(|id| self.setting(id)).map(|s| s.category)) {
                    self.page = Page::Cat(c);
                }
            }
            ui.add_space(8.0);
            let icons = [Icon::COLOR, Icon::TASKBAR, Icon::START, Icon::EXPLORER, Icon::DESKTOP, Icon::MOUSE, Icon::EFFECTS, Icon::LOCKSCREEN];
            for (c, icon) in Category::ALL.into_iter().zip(icons) {
                let staged = self.staged.keys().filter(|id| self.setting(id).is_some_and(|s| s.category == c)).count();
                let sel = self.page == Page::Cat(c) && self.search.is_empty();
                let count = if staged > 0 { Some((staged.to_string(), p.warn)) } else { None };
                if nav_item(ui, icon, c.title(), sel, count).clicked() {
                    self.page = Page::Cat(c);
                    self.search.clear();
                    if self.selected.and_then(|id| self.setting(id)).map(|s| s.category) != Some(c) {
                        self.selected = self.first_in(c);
                    }
                }
            }
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            let n = self.staged.len();
            let review_count = if n > 0 { Some((n.to_string(), p.warn)) } else { None };
            if nav_item(ui, Icon::REVIEW, "Review changes", self.page == Page::Review, review_count).clicked() {
                self.page = Page::Review;
            }
            let active = self.journal.latest_active().len();
            let hist_count = if active > 0 { Some((active.to_string(), p.faint)) } else { None };
            if nav_item(ui, Icon::HISTORY, "History", self.page == Page::History, hist_count).clicked() {
                self.page = Page::History;
            }
            if nav_item(ui, Icon::PROFILE, "Profiles", self.page == Page::Profiles, None).clicked() {
                self.page = Page::Profiles;
            }
            if nav_item(ui, Icon::SETTINGS, "Settings and tools", self.page == Page::Settings, None).clicked() {
                self.page = Page::Settings;
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                // Plain information, in muted colours: which Windows this is, and
                // how TintForge works. Details are in the tooltips.
                let (name, newer) = crate::model::windows_label(self.build, self.insider);
                let name = if self.demo { format!("{name} (invented)") } else { name };
                let mut tip = String::from("TintForge reads the Windows build to show only the options that work on it.");
                if newer.is_some() {
                    tip = format!("{tip}\n\nThis build is newer than TintForge knows (for example an Insider build), so it gets the options of build {}. If Windows refuses a change, TintForge tells you when you apply it.", crate::model::NEWEST_KNOWN);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(n) = &newer {
                    ui.add(egui::Label::new(RichText::new(n).size(11.0).color(p.faint)).wrap()).on_hover_text(&tip);
                }
                rail_line(ui, Icon::INFO, p.faint, &name, p.muted).on_hover_text(&tip);
                ui.add_space(4.0);
                rail_line(ui, Icon::SHIELD, p.ok.gamma_multiply(0.85), "Safe way of working", p.muted).on_hover_text(SAFE_TEXT);
            });
        });
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        let p = pal_ctx(ctx);
        let show_banner = !self.banner.is_empty();
        let show_staged = !self.staged.is_empty() && self.page != Page::Review;
        if !show_staged && !show_banner {
            return;
        }
        egui::TopBottomPanel::top("staged").frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 22, right: 22, top: 12, bottom: 4 })).show(ctx, |ui| {
            if show_banner {
                let explorer = self.banner.contains(&Refresh::Explorer);
                let text = if explorer && self.banner.contains(&Refresh::SignOut) {
                    "Some changes show after Explorer restarts, and some after you sign out and back in."
                } else if explorer {
                    "Some changes show after Explorer restarts. Open File Explorer windows will close."
                } else {
                    "Some changes show after you sign out and back in."
                };
                Frame::new().fill(p.info.gamma_multiply(0.14)).stroke(egui::Stroke::new(1.0_f32, p.info.gamma_multiply(0.5))).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(Icon::INFO.glyph()).color(p.info));
                        ui.label(text);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button(ui, "Later").clicked() {
                                self.banner.clear();
                            }
                            if explorer && widgets::primary_button(ui, "Restart Explorer now", true).clicked() {
                                self.dialog = Some(Dialog::RestartExplorer);
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
            if show_staged {
                Frame::new().fill(p.warn.gamma_multiply(if p.dark { 0.12 } else { 0.08 })).stroke(egui::Stroke::new(1.0_f32, p.warn.gamma_multiply(0.5))).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let n = self.staged.len();
                        ui.label(RichText::new(format!("{n} change{} staged", if n == 1 { "" } else { "s" })).font(semibold(14.0)));
                        ui.label(RichText::new("Nothing has changed yet. Review them, then apply.").color(p.muted));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::primary_button(ui, &Icon::REVIEW.with(&format!("Review {n} change{}", if n == 1 { "" } else { "s" })), true).clicked() {
                                self.page = Page::Review;
                            }
                            if widgets::button(ui, "Discard all").clicked() {
                                self.staged.clear();
                                self.replan();
                            }
                        });
                    });
                });
            }
        });
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        self.toasts.retain(|t| t.until > now);
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        let p = pal_ctx(ctx);
        let mut close = None;
        egui::Area::new(egui::Id::new("toasts")).anchor(egui::Align2::RIGHT_BOTTOM, vec2(-18.0, -18.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            for (i, t) in self.toasts.iter().enumerate() {
                Frame::new().fill(p.card).stroke(egui::Stroke::new(1.0_f32, if t.error { p.danger } else { p.border })).corner_radius(10).inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.horizontal(|ui| {
                        let icon = if t.error { Icon::WARNING } else { Icon::CHECK };
                        ui.label(RichText::new(icon.glyph()).color(if t.error { p.danger } else { p.ok }));
                        ui.add(egui::Label::new(&t.text).wrap());
                        if ui.add(egui::Button::new(RichText::new(Icon::CLOSE.glyph()).size(11.0)).frame(false)).clicked() {
                            close = Some(i);
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });
        if let Some(i) = close {
            self.toasts.remove(i);
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &self.dialog else { return };
        let p = pal_ctx(ctx);
        let close = match dialog {
            Dialog::Message { title, text } => {
                let (title, text) = (title.clone(), text.clone());
                widgets::modal(ctx, "message", 520.0, |ui| {
                    widgets::modal_title(ui, &title);
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(text).color(p.muted)).wrap());
                    });
                    ui.add_space(10.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::primary_button(ui, "OK", true).clicked() {
                            self.dialog = None;
                        }
                    });
                })
            }
            Dialog::RestoreAll => {
                let n = self.journal.latest_active().len();
                let mut go = false;
                let close = widgets::modal(ctx, "restore-all", 480.0, |ui| {
                    widgets::modal_title(ui, "Restore everything TintForge changed?");
                    widgets::para(ui, &format!("{n} value{} go back to what they were before TintForge first changed them. Options TintForge never changed are not touched. An option you changed again yourself since then goes back, too.", if n == 1 { "" } else { "s" }));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::primary_button(ui, &Icon::UNDO.with("Restore everything"), true).clicked() {
                            go = true;
                        }
                        if widgets::button(ui, "Cancel").clicked() {
                            self.dialog = None;
                        }
                    });
                });
                if go {
                    self.dialog = None;
                    let ids = self.journal.ids_all();
                    self.undo_ids(ctx, &ids, "restored");
                }
                close
            }
            Dialog::RestartExplorer => {
                let mut go = false;
                let close = widgets::modal(ctx, "restart-explorer", 480.0, |ui| {
                    widgets::modal_title(ui, "Restart Explorer?");
                    widgets::para(ui, "The taskbar and desktop disappear for a moment and come back with the new settings. Open File Explorer windows close; your other apps stay open.");
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::primary_button(ui, "Restart Explorer", true).clicked() {
                            go = true;
                        }
                        if widgets::button(ui, "Cancel").clicked() {
                            self.dialog = None;
                        }
                    });
                });
                if go {
                    self.dialog = None;
                    self.restart_explorer(ctx);
                }
                close
            }
        };
        if close {
            self.dialog = None;
        }
    }

    fn apply_view(&mut self, ctx: &egui::Context) {
        let Some(view) = self.pending_view.take() else { return };
        let cat = Category::from_key(&view);
        if let Some(c) = cat {
            self.page = Page::Cat(c);
            self.selected = self.first_in(c);
            if c == Category::Taskbar {
                self.selected = Some("taskbar.combine");
            }
            if c == Category::Explorer {
                self.selected = Some("explorer.ext");
            }
            return;
        }
        match view.as_str() {
            "preview" => {
                self.page = Page::Cat(Category::Taskbar);
                self.selected = Some("taskbar.align");
                self.stage("taskbar.align", "left");
            }
            "review" => {
                for (id, k) in crate::demo::staged() {
                    self.stage(id, k);
                }
                self.page = Page::Review;
            }
            "history" => self.page = Page::History,
            "profiles" => self.page = Page::Profiles,
            "settings" => self.page = Page::Settings,
            "search" => {
                self.search = "dark".into();
                self.selected = Some("theme.apps");
            }
            _ => {}
        }
        let _ = ctx;
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        shot.frames = shot.frames.saturating_add(1);
        ctx.request_repaint();
        let settled = ctx.input(|i| i.time) > 2.0 && shot.frames > 30;
        if settled && shot.frames != u32::MAX {
            shot.frames = u32::MAX;
            let path = shot.path.clone();
            let res = match self.hwnd {
                Some(h) => crate::shot::capture_window(h, &path),
                None => Err("no window handle".into()),
            };
            if let Err(e) = res {
                eprintln!("screenshot failed: {e}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_prefs();
    }
}

impl App {
    /// One frame of the whole window (eframe calls it; so do the UI tests).
    pub fn frame(&mut self, ctx: &egui::Context) {
        self.apply_view(ctx);
        self.hover = self.hover_next.take();
        self.rail(ctx);
        self.top_bar(ctx);
        let p = pal_ctx(ctx);
        let searching = !self.search.trim().is_empty();
        if let Page::Cat(_) = self.page {
            super::cards::detail_panel(self, ctx);
        }
        egui::CentralPanel::default().frame(Frame::new().fill(p.bg).inner_margin(Margin::same(22))).show(ctx, |ui| match self.page {
            Page::Cat(c) => {
                if searching {
                    super::cards::search_page(self, ui);
                } else {
                    super::cards::category_page(self, ui, c);
                }
            }
            Page::Review => super::pages::review(self, ui),
            Page::History => super::pages::history(self, ui),
            Page::Profiles => super::pages::profiles(self, ui),
            Page::Settings => super::pages::settings(self, ui),
        });
        self.dialogs(ctx);
        self.toasts(ctx);
        // The preview shows the choice under the pointer one frame later.
        if self.hover != self.hover_next {
            ctx.request_repaint();
        }
        self.handle_screenshot(ctx);
    }
}

fn window_handle(cc: &eframe::CreationContext) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match cc.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// The hover text of "Safe way of working" in the side rail.
const SAFE_TEXT: &str = "TintForge changes only settings Windows itself reads: your account's registry values, two documented sign-in policies and Windows' own settings functions.\n\nNo code injection. No patched system files.\n\nEvery value it replaces is saved first, so each change can be undone in History.";

/// A small icon and text on one line, in the side rail's footer.
fn rail_line(ui: &mut egui::Ui, icon: Icon, icon_colour: Color32, text: &str, colour: Color32) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::proportional(11.5);
    if !icon.glyph().is_empty() {
        job.append(icon.glyph(), 0.0, egui::TextFormat::simple(font.clone(), icon_colour));
        job.append(" ", 0.0, egui::TextFormat::simple(font.clone(), colour));
    }
    job.append(text, 0.0, egui::TextFormat::simple(font, colour));
    ui.add(egui::Label::new(job))
}

/// A row in the side rail.
fn nav_item(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool, count: Option<(String, Color32)>) -> egui::Response {
    let p = theme::pal(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 8.0, p.selected);
        ui.painter().rect_filled(egui::Rect::from_min_size(rect.left_center() - vec2(0.0, 8.0), vec2(3.0, 16.0)), 2.0, p.accent);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, p.hover);
    }
    let fg = if selected { p.text } else { p.muted };
    if !icon.glyph().is_empty() {
        ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::LEFT_CENTER, icon.glyph(), egui::FontId::proportional(15.0), if selected { p.accent } else { p.muted });
    }
    ui.painter().text(rect.left_center() + vec2(40.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(14.0), fg);
    if let Some((text, color)) = count {
        let c = rect.right_center() - vec2(18.0, 0.0);
        ui.painter().rect_filled(egui::Rect::from_center_size(c, vec2(24.0, 18.0)), 9.0, color.gamma_multiply(0.25));
        ui.painter().text(c, egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(11.5), if theme::high_contrast() { p.text } else { color });
    }
    ui.add_space(2.0);
    resp
}
