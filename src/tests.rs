//! Tests against the in-memory system: the catalog, planning, apply, undo,
//! history chains, failures, profiles and the previews.

use crate::backend::{MemorySystem, System};
use crate::catalog;
use crate::engine;
use crate::journal::Journal;
use crate::model::*;
use crate::ops;
use crate::profile;
use std::collections::BTreeSet;

fn sys(build: u32) -> MemorySystem {
    let mut m = MemorySystem::new(build);
    m.admin = true;
    crate::demo::seed_schemes(&mut |t, v| m.put(t, v));
    m
}

const BUILDS: [u32; 7] = [17763, 19045, 22000, 22621, 22631, 26100, 26300];

#[test]
fn catalog_is_consistent_on_every_build() {
    for b in BUILDS {
        let s = sys(b);
        let cat = catalog::build(&s);
        let mut ids = BTreeSet::new();
        for o in &cat {
            assert!(ids.insert(o.id), "duplicate id {}", o.id);
            assert!(!o.desc.is_empty() && !o.title.is_empty(), "{} needs words", o.id);
            if let Kind::Choices(c) = &o.kind {
                let keys: BTreeSet<&str> = c.iter().map(|c| c.key.as_str()).collect();
                assert_eq!(keys.len(), c.len(), "{}: duplicate choice keys", o.id);
                assert!(c.len() >= 2, "{} needs two choices", o.id);
                assert!(keys.contains(o.default.as_str()), "{}: default {} is not a choice", o.id, o.default);
                for ch in c {
                    assert!(!ch.writes.is_empty(), "{} {} writes nothing", o.id, ch.key);
                }
                // On a fresh PC (nothing set) the option reads as its default,
                // except API values, which always have a value.
                let api = c.iter().any(|ch| ch.writes.iter().any(|w| matches!(w.target, Target::Api { .. })));
                if engine::applies(o, b) && !api && o.id != "mouse.scheme" {
                    assert_eq!(engine::current(&s, o).key.as_deref(), Some(o.default.as_str()), "{} on {b}", o.id);
                }
            }
            for c in o.choices() {
                for w in &c.writes {
                    if let Target::Reg { hive: Hive::LocalMachine, path, .. } = &w.target {
                        assert!(path.starts_with(r"SOFTWARE\Policies"), "{}: HKLM writes are only policies", o.id);
                    }
                }
            }
        }
        assert!(cat.len() >= 55, "{} options", cat.len());
        for c in Category::ALL {
            assert!(cat.iter().any(|o| o.category == c && engine::applies(o, b)), "{c:?} is empty on {b}");
        }
    }
}

#[test]
fn build_rules() {
    let cat10 = catalog::build(&sys(19045));
    let cat11 = catalog::build(&sys(22621));
    let cat23 = catalog::build(&sys(22631));
    let get = |c: &[Setting], id: &str| catalog::find(c, id).cloned().unwrap();
    assert!(!engine::applies(&get(&cat10, "taskbar.align"), 19045));
    assert!(engine::applies(&get(&cat11, "taskbar.align"), 22621));
    assert!(engine::applies(&get(&cat10, "taskbar.combine"), 19045));
    assert!(!engine::applies(&get(&cat11, "taskbar.combine"), 22621), "never combine came back in 23H2");
    assert!(engine::applies(&get(&cat23, "taskbar.combine"), 22631));
    assert!(engine::applies(&get(&cat11, "taskbar.chat"), 22621));
    assert!(!engine::applies(&get(&cat23, "taskbar.chat"), 22631), "Chat was removed in 23H2");
    assert!(!engine::applies(&get(&cat11, "taskbar.seconds"), 22000));
    assert!(engine::applies(&get(&cat10, "taskbar.seconds"), 19045));
    assert!(engine::applies(&get(&cat10, "taskbar.news"), 19045));
    assert!(!engine::applies(&get(&cat11, "taskbar.news"), 22621));
    assert!(!engine::applies(&get(&cat10, "explorer.classic_menu"), 19045));
    // A choice that needs a newer build is refused.
    let s = get(&cat11, "explorer.launchto");
    assert!(engine::writes_for(&s, "downloads", 22621).is_err());
    assert!(engine::writes_for(&s, "downloads", 22631).is_ok());
    assert!(engine::writes_for(&get(&cat11, "taskbar.align"), "left", 19045).is_err());
    // Defaults follow the build.
    assert_eq!(get(&cat10, "theme.system").default, "dark");
    assert_eq!(get(&cat11, "theme.system").default, "light");
}

#[test]
fn plan_writes_only_what_differs() {
    let mut m = sys(22631);
    let cat = catalog::build(&m);
    let align = catalog::find(&cat, "taskbar.align").unwrap();
    // Missing TaskbarAl means centred: choosing centre writes nothing.
    assert!(engine::plan(&m, align, "center").unwrap().is_empty());
    let c = engine::plan(&m, align, "left").unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].before, None);
    assert_eq!(c[0].after, Some(RegValue::Dword(0)));
    assert_eq!((c[0].from.as_str(), c[0].to.as_str()), ("Centre", "Left"));
    // Combine writes both the main and the other-displays value.
    let comb = catalog::find(&cat, "taskbar.combine").unwrap();
    assert_eq!(engine::plan(&m, comb, "never").unwrap().len(), 2);
    // Unknown keys are refused.
    assert!(engine::plan(&m, align, "middle").is_err());
    let mut j = Journal::default();
    ops::apply(&mut m, &cat, &mut j, &c, "t");
    assert_eq!(engine::current(&m, align).key.as_deref(), Some("left"));
    assert!(engine::plan(&m, align, "left").unwrap().is_empty());
}

#[test]
fn apply_records_old_values_and_undo_puts_them_back() {
    let mut m = sys(26100);
    m.put(Target::hkcu(catalog::ADV, "HideFileExt"), RegValue::Dword(1));
    let cat = catalog::build(&m);
    let mut j = Journal::default();
    let ext = catalog::find(&cat, "explorer.ext").unwrap();
    let accent = catalog::find(&cat, "theme.accent").unwrap();
    let mut changes = engine::plan(&m, ext, "show").unwrap();
    changes.extend(engine::plan(&m, accent, "#e81123").unwrap());
    let done = ops::apply(&mut m, &cat, &mut j, &changes, "Applied 2 changes");
    assert!(done.errors().is_empty());
    assert_eq!(j.batches.len(), 1);
    assert_eq!(j.entries.len(), 8);
    assert!(m.refreshed.contains(&Refresh::Shell) && m.refreshed.contains(&Refresh::Theme));
    assert_eq!(done.manual, vec![Refresh::Explorer], "the accent asks for an Explorer restart");
    assert_eq!(engine::current(&m, accent).key.as_deref(), Some("#e81123"));
    // Undo just the accent: the extension setting stays.
    let ids = j.ids_of_setting("theme.accent");
    let u = ops::undo(&mut m, &cat, &mut j, &ids);
    assert!(u.errors().is_empty());
    assert_eq!(u.closed, 7);
    assert_eq!(engine::current(&m, accent).key.as_deref(), Some(crate::accent::DEFAULT));
    assert_eq!(m.get(&Target::hkcu(crate::accent::ACCENT, "AccentPalette")).unwrap(), None, "values that did not exist are deleted again");
    assert_eq!(engine::current(&m, ext).key.as_deref(), Some("show"));
    // Then everything.
    let all = j.ids_all();
    ops::undo(&mut m, &cat, &mut j, &all);
    assert_eq!(m.get(&Target::hkcu(catalog::ADV, "HideFileExt")).unwrap(), Some(RegValue::Dword(1)));
    assert_eq!(j.active().count(), 0);
}

#[test]
fn undoing_an_older_change_keeps_the_newer_one_and_its_undo_goes_all_the_way_back() {
    let mut m = sys(22631);
    let cat = catalog::build(&m);
    let mut j = Journal::default();
    let s = catalog::find(&cat, "taskbar.search").unwrap();
    let c1 = engine::plan(&m, s, "icon").unwrap();
    ops::apply(&mut m, &cat, &mut j, &c1, "first");
    let c2 = engine::plan(&m, s, "hidden").unwrap();
    ops::apply(&mut m, &cat, &mut j, &c2, "second");
    let first = j.ids_of_batch(j.batches[0].id);
    ops::undo(&mut m, &cat, &mut j, &first);
    assert_eq!(engine::current(&m, s).key.as_deref(), Some("hidden"), "the newer change stays");
    let rest = j.ids_all();
    ops::undo(&mut m, &cat, &mut j, &rest);
    assert_eq!(m.get(&Target::hkcu(catalog::SEARCH, "SearchboxTaskbarMode")).unwrap(), None, "back to not set at all");
}

#[test]
fn failures_are_reported_and_not_recorded() {
    let mut m = sys(26100);
    m.fail.insert("taskbarda".into());
    let cat = catalog::build(&m);
    let mut j = Journal::default();
    let mut changes = engine::plan(&m, catalog::find(&cat, "taskbar.widgets").unwrap(), "off").unwrap();
    changes.extend(engine::plan(&m, catalog::find(&cat, "taskbar.taskview").unwrap(), "off").unwrap());
    let done = ops::apply(&mut m, &cat, &mut j, &changes, "t");
    assert_eq!(done.errors().len(), 1);
    assert_eq!(done.ok(), 1);
    assert_eq!(j.entries.len(), 1, "only the change that worked is in the history");
    assert!(!j.is_changed("taskbar.widgets"));
}

#[test]
fn admin_only_policies_fail_without_rights() {
    let mut m = sys(26100);
    m.admin = false;
    let cat = catalog::build(&m);
    let s = catalog::find(&cat, "lock.acrylic").unwrap();
    assert!(s.needs_admin());
    let c = engine::plan(&m, s, "on").unwrap();
    assert_eq!(engine::admin_count(&c), 1);
    let done = ops::apply(&mut m, &cat, &mut Journal::default(), &c, "t");
    assert!(done.errors()[0].contains("administrator"));
}

/// A system whose writes "work" but are not kept (like a protected value).
struct Forgetful(MemorySystem);
impl System for Forgetful {
    fn get(&self, t: &Target) -> crate::backend::Res<Snap> {
        self.0.get(t)
    }
    fn set(&mut self, _: &Target, _: &Snap) -> crate::backend::Res<()> {
        Ok(())
    }
    fn values(&self, h: Hive, p: &str) -> crate::backend::Res<Vec<(String, RegValue)>> {
        self.0.values(h, p)
    }
    fn refresh(&mut self, r: Refresh) -> crate::backend::Res<()> {
        self.0.refresh(r)
    }
    fn build(&self) -> u32 {
        self.0.build
    }
    fn is_admin(&self) -> bool {
        true
    }
}

#[test]
fn writes_are_read_back() {
    let mut f = Forgetful(sys(26100));
    let cat = catalog::build(&f);
    let c = engine::plan(&f, catalog::find(&cat, "taskbar.widgets").unwrap(), "off").unwrap();
    let done = ops::apply(&mut f, &cat, &mut Journal::default(), &c, "t");
    assert!(done.errors()[0].contains("did not keep"), "{:?}", done.errors());
}

#[test]
fn classic_menu_key_and_schedule_values() {
    let mut m = sys(22631);
    let cat = catalog::build(&m);
    let mut j = Journal::default();
    let menu = catalog::find(&cat, "explorer.classic_menu").unwrap();
    let c = engine::plan(&m, menu, "classic").unwrap();
    assert!(matches!(c[0].target, Target::Key { .. }));
    ops::apply(&mut m, &cat, &mut j, &c, "t");
    assert_eq!(engine::current(&m, menu).key.as_deref(), Some("classic"));
    let sch = catalog::find(&cat, "theme.schedule").unwrap();
    assert!(engine::plan(&m, sch, "07:00-07:00").is_err());
    assert!(engine::plan(&m, sch, "7am").is_err());
    let c = engine::plan(&m, sch, "06:30-20:15").unwrap();
    ops::apply(&mut m, &cat, &mut j, &c, "t");
    assert_eq!(engine::current(&m, sch).label, "Light from 06:30, dark from 20:15");
    let all = j.ids_all();
    ops::undo(&mut m, &cat, &mut j, &all);
    assert_eq!(engine::current(&m, menu).key.as_deref(), Some("new"));
    assert_eq!(engine::current(&m, sch).key.as_deref(), Some("off"));
}

#[test]
fn pictures_must_be_pictures() {
    let m = sys(26100);
    let cat = catalog::build(&m);
    let wp = catalog::find(&cat, "desktop.wallpaper").unwrap();
    assert!(engine::plan(&m, wp, r"C:\x\notes.txt").is_err());
    let c = engine::plan(&m, wp, r"C:\x\Lake.JPG").unwrap();
    assert_eq!(c[0].target, Target::api(Api::Wallpaper));
    assert_eq!(engine::label_for(wp, r"C:\x\Lake.JPG"), "Lake.JPG");
}

#[test]
fn cursor_schemes_come_from_windows_and_match_by_name() {
    let mut m = sys(26100);
    let cat = catalog::build(&m);
    let s = catalog::find(&cat, "mouse.scheme").unwrap();
    let keys: Vec<&str> = s.choices().iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys[0], "Windows Default");
    assert!(keys.contains(&"Windows Black") && keys.contains(&"Windows Inverted"));
    assert_eq!(s.choices()[0].writes.len(), 19);
    assert_eq!(engine::current(&m, s).key.as_deref(), Some("Windows Default"));
    // Windows sometimes writes expanded paths; the name still counts.
    m.put(Target::hkcu(catalog::CURSORS, ""), RegValue::String("Windows Black".into()));
    m.put(Target::hkcu(catalog::CURSORS, "Arrow"), RegValue::String(r"C:\Windows\cursors\arrow_r.cur".into()));
    assert_eq!(engine::current(&m, s).key.as_deref(), Some("Windows Black"));
}

#[test]
fn profiles_stage_only_what_differs_and_skip_what_is_missing() {
    let m = sys(19045);
    let cat = catalog::build(&m);
    let classic = profile::presets().into_iter().find(|p| p.name == "Classic feel").unwrap();
    let (changes, problems) = engine::plan_many(&m, &cat, &classic.wanted());
    assert!(problems.iter().any(|p| p.contains("Taskbar alignment")), "{problems:?}");
    assert!(changes.iter().any(|c| c.setting == "explorer.ext"));
    let exported = profile::export(&m, &cat, "x", false);
    assert!(!exported.options.contains_key("desktop.wallpaper"));
    assert_eq!(exported.options.get("explorer.ext").map(String::as_str), Some("hide"));
    let (again, _) = engine::plan_many(&m, &cat, &exported.wanted());
    assert!(again.is_empty(), "a profile of the current look changes nothing: {again:?}");
    let defaults = profile::windows_defaults(&cat, 19045);
    let (d, _) = engine::plan_many(&m, &cat, &defaults.wanted());
    assert!(d.is_empty(), "a fresh PC is already at the defaults: {d:?}");
}

#[test]
fn demo_is_read_only_and_consistent() {
    let mut m = crate::demo::system();
    let cat = catalog::build(&m);
    let s = catalog::find(&cat, "taskbar.align").unwrap();
    let c = engine::plan(&m, s, "left").unwrap();
    let done = ops::apply(&mut m, &cat, &mut Journal::default(), &c, "t");
    assert_eq!(done.ok(), 0);
    let j = crate::demo::journal();
    assert_eq!(j.batches.len(), 3);
    assert!(!j.is_changed("taskbar.widgets") && j.is_changed("explorer.ext"));
    for (id, k) in crate::demo::staged() {
        let s = catalog::find(&cat, id).unwrap();
        assert!(!engine::plan(&m, s, k).unwrap().is_empty(), "{id} {k} changes something in the demo");
    }
}

#[test]
fn every_preview_draws_for_every_choice() {
    use crate::ui::preview::{draw, Mock, Pics};
    use eframe::egui;
    for b in [19045, 26100] {
        let m = sys(b);
        let cat = catalog::build(&m);
        let keys: std::collections::HashMap<String, String> = cat.iter().map(|s| (s.id.to_string(), engine::current(&m, s).key.unwrap_or_default())).collect();
        let base = Mock::new(keys, b);
        let ctx = egui::Context::default();
        let mut drawn = 0;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(320.0, 200.0));
                for s in &cat {
                    let mut ks: Vec<String> = s.choices().iter().map(|c| c.key.clone()).collect();
                    ks.extend(["#e81123".into(), "auto".into(), "07:00-19:00".into(), "off".into(), r"C:\p\a.jpg".into(), String::new()]);
                    for k in ks {
                        draw(ui.painter(), rect, s.scene, &base.with(s.id, &k), &Pics::default(), s.id);
                        drawn += 1;
                    }
                }
            });
        });
        assert!(drawn > 300);
    }
}

#[test]
fn newer_builds_get_the_newest_known_options() {
    // An Insider build (26300) is newer than TintForge knows: it must offer
    // exactly what 26100 offers, not fewer options or "unsupported".
    let known = sys(NEWEST_KNOWN);
    let newer = sys(26300);
    let a = catalog::build(&known);
    let b = catalog::build(&newer);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.id, y.id);
        assert_eq!(engine::applies(x, NEWEST_KNOWN), engine::applies(y, 26300), "{}", x.id);
        let kx: Vec<&str> = engine::choices_for(x, NEWEST_KNOWN).iter().map(|c| c.key.as_str()).collect();
        let ky: Vec<&str> = engine::choices_for(y, 26300).iter().map(|c| c.key.as_str()).collect();
        assert_eq!(kx, ky, "{}", x.id);
    }
}

#[test]
fn windows_label_is_plain_information() {
    assert_eq!(windows_label(26100, false), ("Windows 11 · build 26100".to_string(), None));
    assert_eq!(windows_label(19045, false).0, "Windows 10 · build 19045");
    let (name, note) = windows_label(26300, true);
    assert_eq!(name, "Windows 11 Insider · build 26300");
    let note = note.expect("a note for a newer build");
    assert!(note.contains("26100") && note.starts_with("Newer than TintForge knows"), "{note}");
    assert!(windows_label(26300, false).1.is_some());
}

fn entry_change(from: u32, to: u32) -> engine::Outcome {
    let d = |n| Some(RegValue::Dword(n));
    engine::Outcome {
        change: engine::Change {
            setting: "x".into(),
            title: "X".into(),
            from: from.to_string(),
            to: to.to_string(),
            to_key: String::new(),
            target: Target::hkcu(catalog::ADV, "X"),
            before: d(from),
            after: d(to),
        },
        error: None,
        altered: false,
    }
}

#[test]
fn undoing_older_entries_keeps_the_first_value_for_the_one_that_stays() {
    let mut j = Journal::default();
    for (a, b) in [(1, 2), (2, 3), (3, 4)] {
        j.record("t", &[entry_change(a, b)], 0);
    }
    let ids: Vec<u64> = j.entries.iter().map(|e| e.id).collect();
    let steps = j.undo_plan(&ids[..2]);
    assert!(steps.iter().all(|s| s.change.is_none()), "both were replaced later: nothing to write");
    j.commit_undo(&steps, |_| true);
    let left = j.latest_active();
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].before.clone(), left[0].from.as_str()), (Some(RegValue::Dword(1)), "1"));
}

#[test]
fn a_damaged_history_is_kept_and_the_copy_is_used() {
    let dir = std::env::temp_dir().join(format!("tintforge-journal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut j = Journal::default();
    j.record("one", &[entry_change(1, 2)], 0);
    j.save(&dir).unwrap();
    let one = j.clone();
    j.record("two", &[entry_change(2, 3)], 0);
    j.save(&dir).unwrap();
    assert_eq!(Journal::open(&dir), (j, None));
    std::fs::write(Journal::path(&dir), "{ half").unwrap();
    let (back, note) = Journal::open(&dir);
    assert_eq!(back, one);
    assert!(note.unwrap().contains("journal.damaged-1.json"));
    assert_eq!(std::fs::read_to_string(dir.join("journal.damaged-1.json")).unwrap(), "{ half");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pointer_schemes_as_a_real_pc_lists_them() {
    let mut m = MemorySystem::new(26100);
    let own = catalog::default_scheme_paths();
    let hklm = |n: &str| Target::reg(Hive::LocalMachine, catalog::SCHEMES, n);
    let res = r"@%systemroot%\system32\main.cpl,-1020";
    m.put(hklm("Windows Aero"), RegValue::ExpandString(format!("{own},{res}")));
    m.put(hklm("Windows Aero L"), RegValue::ExpandString(format!("{},{res}", own.replace(".cur", "_l.cur"))));
    m.put(hklm("Windows Aero XL)"), RegValue::ExpandString(format!("{},{res}", own.replace(".cur", "_xl.cur"))));
    let cat = catalog::build(&m);
    let s = catalog::find(&cat, "mouse.scheme").unwrap();
    let labels: Vec<&str> = s.choices().iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels.iter().filter(|l| l.starts_with("Windows Default")).count(), 3, "{labels:?}");
    assert!(!labels.iter().any(|l| l.contains("Aero")), "{labels:?}");
    // In use under Windows' own name, with the paths written out.
    m.put(Target::hkcu(catalog::CURSORS, ""), RegValue::String("Windows Aero".into()));
    let root = std::env::var("SystemRoot").unwrap();
    for w in s.choices()[0].writes.iter().take(17) {
        let v = w.val.as_ref().unwrap().as_str().unwrap().replace("%SystemRoot%", &root);
        m.put(w.target.clone(), RegValue::String(v));
    }
    assert_eq!(engine::current(&m, s).key.as_deref(), Some("Windows Default"));
}

#[test]
fn numbers_between_the_choices_are_shown() {
    let mut m = sys(26100);
    let cat = catalog::build(&m);
    let now = |m: &MemorySystem, id: &str| engine::current(m, catalog::find(&cat, id).unwrap());
    m.put(Target::api(Api::MouseSpeed), RegValue::Dword(5));
    assert_eq!(now(&m, "mouse.speed").label, "Custom (5 of 20)");
    m.put(Target::api(Api::WheelLines), RegValue::Dword(7));
    assert_eq!(now(&m, "mouse.wheel").label, "Custom (7 lines)");
    for (n, key) in [(0, "off"), (1, "off"), (4, "on")] {
        m.put(Target::api(Api::MouseTrails), RegValue::Dword(n));
        assert_eq!(now(&m, "mouse.trails").key.as_deref(), Some(key));
    }
    // One screen's taskbar level alone is enough.
    m.put(Target::hkcu(catalog::ADV, "TaskbarGlomLevel"), RegValue::Dword(2));
    assert_eq!(now(&m, "taskbar.combine").key.as_deref(), Some("never"));
}
