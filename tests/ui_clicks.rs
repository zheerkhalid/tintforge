//! Clicks on the real window code, with synthetic pointer input (egui_kittest).
//!
//! TintForge 1.0.0 shipped with option cards whose whole-card click area was
//! registered on top of their buttons, so no choice could be clicked and
//! nothing could be staged. These tests click the buttons the way a mouse
//! does (pointer move, press, release at the button's centre) and check that
//! the change is staged, on every page, for the demo and for a sandboxed
//! "real" PC (registry under HKCU\Software\TintForgeTest\..., deleted
//! afterwards), at the default window size and at 1920x1140, on build 26100
//! and on the newer Insider build 26300.

use eframe::egui::{self, accesskit::Role, Rect, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tintforge::backend::System;
use tintforge::engine;
use tintforge::journal::Journal;
use tintforge::model::{Category, Kind};
use tintforge::prefs::Prefs;
use tintforge::registry::{RegistrySystem, SANDBOX_BASE};
use tintforge::ui::{App, Options, Page};

const SIZES: [Vec2; 2] = [Vec2::new(1440.0, 880.0), Vec2::new(1920.0, 1140.0)];
const BUILDS: [u32; 2] = [26100, 26300];
/// The detail pane on the right (452 wide).
const DETAIL_W: f32 = 452.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Demo,
    Sandbox,
}

struct State {
    app: App,
    styled: bool,
}

/// A window over the demo or a sandbox; the sandbox key is deleted on drop.
struct Rig<'a> {
    h: Harness<'a, State>,
    size: Vec2,
    root: Option<String>,
}

impl Drop for Rig<'_> {
    fn drop(&mut self) {
        if let Some(root) = &self.root {
            if let Ok(s) = RegistrySystem::sandbox(root, 0) {
                let _ = s.delete_sandbox();
            }
            let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
            if let Ok(k) = hkcu.open_subkey(SANDBOX_BASE) {
                if k.enum_keys().count() == 0 && k.enum_values().count() == 0 {
                    let _ = hkcu.delete_subkey(SANDBOX_BASE);
                }
            }
        }
    }
}

fn rig(mode: Mode, size: Vec2, build: u32, name: &str) -> Rig<'static> {
    let scratch = egui::Context::default();
    let (app, root) = match mode {
        Mode::Demo => {
            let mut m = tintforge::demo::system();
            m.build = build;
            let o = Options { demo: true, ..Default::default() };
            (App::with_system(&scratch, Box::new(m), tintforge::demo::journal(), Prefs { card_previews: true, ..Default::default() }, o), None)
        }
        Mode::Sandbox => {
            let root = format!(r"{SANDBOX_BASE}\ui-{name}-{}-{}-{}", size.x as u32, build, std::process::id());
            let mut sys = RegistrySystem::sandbox(&root, build).expect("sandbox");
            tintforge::demo::seed_schemes(&mut |t, v| sys.set(&t, &Some(v)).expect("seed"));
            let o = Options { sandbox_root: Some(root.clone()), ..Default::default() };
            (App::with_system(&scratch, Box::new(sys), Journal::default(), Prefs::default(), o), Some(root))
        }
    };
    assert_eq!(app.build, build);
    let h = Harness::builder().with_size(size).with_max_steps(64).build_state(
        |ctx, st: &mut State| {
            if !st.styled {
                // Fonts take effect from the next frame on.
                st.app.install_style(ctx);
                st.styled = true;
                ctx.request_repaint();
                return;
            }
            st.app.frame(ctx);
        },
        State { app, styled: false },
    );
    let mut r = Rig { h, size, root };
    r.settle();
    r
}

impl Rig<'_> {
    fn app(&mut self) -> &mut App {
        &mut self.h.state_mut().app
    }

    fn settle(&mut self) {
        self.h.run_steps(4);
    }

    fn open(&mut self, page: Page) {
        let app = self.app();
        app.page = page;
        if let Page::Cat(c) = page {
            app.selected = app.first_in(c);
        }
        self.settle();
    }

    fn on_screen(&self, r: Rect) -> bool {
        r.min.y >= 0.0 && r.max.y <= self.size.y && r.min.x >= 0.0 && r.max.x <= self.size.x
    }

    /// The centre-panel (not detail pane) buttons with this text, top to bottom.
    fn card_buttons(&self, label: &str) -> Vec<Rect> {
        let edge = self.size.x - DETAIL_W;
        self.h.query_all_by_role_and_label(Role::Button, label).map(|n| n.rect()).filter(|r| r.max.x < edge && self.on_screen(*r)).collect()
    }

    fn detail_buttons(&self, label: &str) -> Vec<Rect> {
        let edge = self.size.x - DETAIL_W;
        self.h.query_all_by_role_and_label(Role::Button, label).map(|n| n.rect()).filter(|r| r.min.x >= edge && self.on_screen(*r)).collect()
    }

    /// A real mouse click: move there, press, release.
    fn click_at(&mut self, r: Rect) {
        let pos = r.center();
        let input = self.h.input_mut();
        input.events.push(egui::Event::PointerMoved(pos));
        input.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
        self.h.step();
        let input = self.h.input_mut();
        input.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
        self.settle();
    }

    fn click_button(&mut self, label: &str) {
        let r = self.h.get_by_role_and_label(Role::Button, label).rect();
        self.click_at(r);
    }

    fn has_text(&self, text: &str) -> bool {
        self.h.query_by_label_contains(text).is_some()
    }
}

/// Settings on a category page in page order, and the ones shown as segmented buttons.
fn segmented_on(app: &App, c: Category) -> Vec<(&'static str, Vec<(String, String)>)> {
    app.catalog
        .iter()
        .filter(|s| s.category == c && engine::applies(s, app.build))
        .filter_map(|s| {
            let Kind::Choices(_) = &s.kind else { return None };
            let ch: Vec<(String, String)> = engine::choices_for(s, app.build).into_iter().map(|c| (c.key.clone(), c.label.clone())).collect();
            let total: usize = ch.iter().map(|c| c.1.len()).sum();
            (ch.len() <= 6 && total <= 72).then_some((s.id, ch))
        })
        .collect()
}

/// On a category page, clicks a choice on the first option card that has
/// choice buttons, and checks it is staged (and shows in the staged bar).
fn stage_by_click(r: &mut Rig, c: Category) {
    r.open(Page::Cat(c));
    assert!(r.app().staged.is_empty());
    let app = &r.h.state().app;
    let first_card = app.catalog.iter().find(|s| s.category == c && engine::applies(s, app.build)).map(|s| s.id);
    let list = segmented_on(app, c);
    let (id, choices) = list.first().cloned().unwrap_or_else(|| panic!("{c:?}: no option with choice buttons"));
    let cur = app.current_key(id);
    let (key, label) = choices.iter().find(|(k, _)| Some(k) != cur.as_ref()).cloned().expect("another choice");
    // Earlier cards have no choice buttons, so the first such button is this card's.
    let rect = *r.card_buttons(&label).first().unwrap_or_else(|| panic!("{c:?}: no '{label}' button for {id} on screen"));
    r.click_at(rect);
    let app = &r.h.state().app;
    assert_eq!(app.staged.get(id), Some(&key), "{c:?}: clicking '{label}' on {id} did not stage it");
    assert_eq!(app.staged.len(), 1, "{c:?}: one click, one staged change");
    assert_eq!(app.selected, Some(id), "{c:?}: the clicked card becomes the selected one");
    assert!(r.has_text("1 change staged"), "{c:?}: the staged bar shows");
    let _ = first_card;
}

fn every_case(mut f: impl FnMut(Mode, Vec2, u32)) {
    for mode in [Mode::Demo, Mode::Sandbox] {
        for size in SIZES {
            for build in BUILDS {
                f(mode, size, build);
            }
        }
    }
}

#[test]
fn taskbar_alignment_choice_is_staged_by_a_click() {
    // The case from the bug report: Taskbar page, first card focused, click "Centre"/"Left".
    every_case(|mode, size, build| {
        let mut r = rig(mode, size, build, "align");
        r.open(Page::Cat(Category::Taskbar));
        assert_eq!(r.app().selected, Some("taskbar.align"));
        let cur = r.app().current_key("taskbar.align").expect("alignment reads");
        let (key, label) = if cur == "left" { ("center", "Centre") } else { ("left", "Left") };
        let card = r.card_buttons(label);
        assert!(!card.is_empty(), "{mode:?} {size:?} {build}: no '{label}' on the card");
        r.click_at(card[0]);
        assert_eq!(r.app().staged.get("taskbar.align").map(String::as_str), Some(key), "{mode:?} {size:?} {build}: card click lost");
        assert!(r.has_text("1 change staged"), "{mode:?} {size:?} {build}: no staged bar");
        // Clicking the value it has now again un-stages.
        let now_label = if key == "left" { "Centre" } else { "Left" };
        let again = r.card_buttons(now_label)[0];
        r.click_at(again);
        assert!(r.app().staged.is_empty(), "{mode:?} {size:?} {build}: picking the current value again un-stages");
        // The same choice in the detail pane on the right.
        let detail = r.detail_buttons(label);
        assert!(!detail.is_empty(), "{mode:?} {size:?} {build}: no '{label}' in the detail pane");
        r.click_at(detail[0]);
        assert_eq!(r.app().staged.get("taskbar.align").map(String::as_str), Some(key), "{mode:?} {size:?} {build}: detail pane click lost");
    });
}

#[test]
fn every_category_page_stages_a_click() {
    every_case(|mode, size, build| {
        for c in Category::ALL {
            let mut r = rig(mode, size, build, c.key());
            stage_by_click(&mut r, c);
        }
    });
}

#[test]
fn details_button_and_card_background_select_the_card() {
    every_case(|mode, size, build| {
        let mut r = rig(mode, size, build, "details");
        r.open(Page::Cat(Category::Taskbar));
        let first = r.app().selected;
        let details = r.card_buttons("Details ›");
        assert!(!details.is_empty(), "{mode:?} {size:?} {build}: no Details buttons");
        r.click_at(details[0]);
        let picked = r.app().selected;
        assert_ne!(picked, first, "{mode:?} {size:?} {build}: Details did nothing");
        assert!(r.app().staged.is_empty(), "Details stages nothing");
        // A click on a card's description (no widget there) selects that card.
        let app = &r.h.state().app;
        let s = app.catalog.iter().find(|s| s.id == "taskbar.align").unwrap();
        let desc = s.desc;
        let edge = size.x - DETAIL_W;
        let rect = r.h.query_all_by_label(desc).map(|n| n.rect()).find(|rc| rc.max.x < edge).expect("description on the card");
        r.click_at(rect);
        assert_eq!(r.app().selected, Some("taskbar.align"), "{mode:?} {size:?} {build}: a click on the card selects it");
    });
}

#[test]
fn review_profiles_settings_and_history_buttons_work() {
    every_case(|mode, size, build| {
        let mut r = rig(mode, size, build, "pages");
        // Profiles: a built-in profile stages its changes and opens Review.
        r.open(Page::Profiles);
        let stage = r.h.query_all(egui_kittest::kittest::By::new().role(Role::Button).label_contains("Stage ")).map(|n| n.rect()).find(|rc| r.on_screen(*rc));
        let stage = stage.expect("a Stage button on Profiles");
        r.click_at(stage);
        let n = r.app().staged.len();
        assert!(n > 0, "{mode:?} {size:?} {build}: Profiles stage button");
        assert_eq!(r.app().page, Page::Review);
        // Review: remove one, then discard all.
        let rm = r.h.query_all_by_role_and_label(Role::Button, "Remove from this list").next().expect("remove button").rect();
        r.click_at(rm);
        assert_eq!(r.app().staged.len(), n - 1, "{mode:?} {size:?} {build}: Remove from this list");
        if n > 1 {
            r.click_button("Discard all");
            assert!(r.app().staged.is_empty(), "{mode:?} {size:?} {build}: Discard all");
        }
        // Settings: the theme choice and the card previews switch.
        r.open(Page::Settings);
        let light = r.h.get_by_label("Light").rect();
        r.click_at(light);
        assert_eq!(r.app().prefs.theme, tintforge::prefs::ThemeChoice::Light, "{mode:?} {size:?} {build}: theme choice");
        let before = r.app().prefs.card_previews;
        let cb = r.h.query_all_by_role(Role::CheckBox).next().expect("previews switch").rect();
        r.click_at(cb);
        assert_ne!(r.app().prefs.card_previews, before, "{mode:?} {size:?} {build}: previews switch");
        // History: demo has invented entries; the sandbox applies a change for real
        // (inside the sandbox key) and undoes it from History.
        if mode == Mode::Sandbox {
            stage_by_click(&mut r, Category::Taskbar);
            r.open(Page::Review);
            let apply = r.h.query_all_by_label_contains("Apply 1 change").map(|n| n.rect()).next().expect("apply button");
            r.click_at(apply);
            assert!(r.app().staged.is_empty(), "{mode:?} {size:?} {build}: apply");
            assert_eq!(r.app().journal.latest_active().len(), 1);
            r.open(Page::History);
            let undo = r.h.query_all_by_label_contains("Undo this apply").map(|n| n.rect()).next().expect("undo button");
            r.click_at(undo);
            assert!(r.app().journal.latest_active().is_empty(), "{mode:?} {size:?} {build}: undo from History");
        } else {
            r.open(Page::History);
            assert!(r.has_text("History"));
        }
    });
}

#[test]
fn search_results_stage_a_click() {
    every_case(|mode, size, build| {
        let mut r = rig(mode, size, build, "search");
        r.app().search = "taskbar alignment".into();
        r.open(Page::Cat(Category::Theme));
        let cur = r.app().current_key("taskbar.align").unwrap();
        let label = if cur == "left" { "Centre" } else { "Left" };
        let b = r.card_buttons(label)[0];
        r.click_at(b);
        assert!(r.app().staged.contains_key("taskbar.align"), "{mode:?} {size:?} {build}: search card click");
    });
}

#[test]
fn staged_choices_go_along_to_the_window_started_as_administrator() {
    let dir = std::env::temp_dir().join(format!("tintforge-carry-{}", std::process::id()));
    every_case(|mode, size, build| {
        let mut r = rig(mode, size, build, "taskbar");
        let cur = r.app().current_key("taskbar.align").unwrap();
        let want = if cur == "left" { "centre" } else { "left" };
        let want = r.app().setting("taskbar.align").unwrap().choices().iter().map(|c| c.key.clone()).find(|k| *k != cur).unwrap_or(want.into());
        r.app().stage("taskbar.align", &want);
        r.app().carry_staged(&dir);
        let mut next = rig(mode, size, build, "taskbar");
        next.app().staged.clear();
        next.app().take_carried(&dir);
        assert_eq!(next.app().staged.get("taskbar.align"), Some(&want));
        assert_eq!(next.app().page, Page::Review);
        // Only once.
        next.app().staged.clear();
        next.app().take_carried(&dir);
        assert!(next.app().staged.is_empty());
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn switching_the_schedule_on_changes_the_look_at_once() {
    every_case(|mode, size, build| {
        if mode != Mode::Sandbox {
            return;
        }
        let mut r = rig(mode, size, build, "taskbar");
        // Light and dark around a minute from now cannot flip during the test.
        let now = tintforge::winapi::local_minutes();
        let (light, dark) = ((now + 1440 - 60) % 1440, (now + 600) % 1440);
        for (l, d, look) in [(light, dark, "light"), (dark, light, "dark")] {
            r.app().stage("theme.schedule", &tintforge::schedule::key(l, d));
            let ctx = r.h.ctx.clone();
            r.app().apply_staged(&ctx);
            assert_eq!(r.app().current_key("theme.apps").as_deref(), Some(look));
        }
    });
}
