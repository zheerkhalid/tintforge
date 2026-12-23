//! `--demo`: an invented PC in memory. Nothing is read from or written to
//! the real Windows; Apply is switched off.

use crate::backend::MemorySystem;
use crate::catalog::*;
use crate::journal::Journal;
use crate::model::{Api, Hive, RegValue, Target};

pub const BUILD: u32 = 26100;

fn d(v: u32) -> RegValue {
    RegValue::Dword(v)
}

/// Pointer schemes as Windows lists them (HKLM), for the demo and the tests.
pub fn seed_schemes(put: &mut dyn FnMut(Target, RegValue)) {
    let set = |files: [&str; 17]| -> String { files.iter().map(|f| if f.is_empty() { String::new() } else { format!(r"%SystemRoot%\cursors\{f}") }).collect::<Vec<_>>().join(",") };
    let aero = |suffix: &str| -> String {
        let f = |b: &str| if b.is_empty() { String::new() } else { format!("{b}{suffix}") };
        let names = ["aero_arrow", "aero_helpsel", "aero_working", "aero_busy", "", "", "aero_pen", "aero_unavail", "aero_ns", "aero_ew", "aero_nwse", "aero_nesw", "aero_move", "aero_up", "aero_link", "aero_pin", "aero_person"];
        let ext = ["cur", "cur", "ani", "ani", "", "", "cur", "cur", "cur", "cur", "cur", "cur", "cur", "cur", "cur", "cur", "cur"];
        names.iter().zip(ext).map(|(n, e)| if n.is_empty() { String::new() } else { format!(r"%SystemRoot%\cursors\{}.{e}", f(n)) }).collect::<Vec<_>>().join(",")
    };
    let mut add = |name: &str, v: String| put(Target::reg(Hive::LocalMachine, SCHEMES, name), RegValue::ExpandString(v));
    add("Windows Default", aero(""));
    add("Windows Default (large)", aero("_l"));
    add("Windows Default (extra large)", aero("_xl"));
    let black = ["arrow_r.cur", "help_r.cur", "wait_r.cur", "busy_r.cur", "cross_r.cur", "beam_r.cur", "pen_r.cur", "no_r.cur", "size4_r.cur", "size3_r.cur", "size2_r.cur", "size1_r.cur", "move_r.cur", "up_r.cur", "aero_link.cur", "aero_pin.cur", "aero_person.cur"];
    add("Windows Black", set(black));
    let inv = ["arrow_i.cur", "help_i.cur", "wait_i.cur", "busy_i.cur", "cross_i.cur", "beam_i.cur", "pen_i.cur", "no_i.cur", "size4_i.cur", "size3_i.cur", "size2_i.cur", "size1_i.cur", "move_i.cur", "up_i.cur", "aero_link.cur", "aero_pin.cur", "aero_person.cur"];
    add("Windows Inverted", set(inv));
    let std_ = ["arrow_m.cur", "help_m.cur", "wait_m.cur", "busy_m.cur", "cross_m.cur", "beam_m.cur", "pen_m.cur", "no_m.cur", "size4_m.cur", "size3_m.cur", "size2_m.cur", "size1_m.cur", "move_m.cur", "up_m.cur", "aero_link.cur", "aero_pin.cur", "aero_person.cur"];
    add("Windows Standard", set(std_));
}

/// The invented PC: Windows 11 24H2, a few things already customised.
pub fn system() -> MemorySystem {
    let mut m = MemorySystem::new(BUILD);
    seed_schemes(&mut |t, v| m.put(t, v));
    let hk = Target::hkcu;
    m.put(hk(PERS, "AppsUseLightTheme"), d(1));
    m.put(hk(PERS, "SystemUsesLightTheme"), d(0));
    m.put(hk(PERS, "EnableTransparency"), d(1));
    m.put(hk(DESK, "AutoColorization"), d(0));
    m.put(hk(crate::accent::ACCENT, "AccentColorMenu"), d(crate::accent::abgr([0x74, 0x4d, 0xa9])));
    m.put(hk(ADV, "TaskbarAl"), d(1));
    m.put(hk(ADV, "ShowTaskViewButton"), d(1));
    m.put(hk(SEARCH, "SearchboxTaskbarMode"), d(2));
    m.put(hk(ADV, "HideFileExt"), d(0));
    m.put(hk(ADV, "Start_IrisRecommendations"), d(0));
    m.put(hk(ADV, "Hidden"), d(2));
    m.put(hk(CURSORS, ""), RegValue::String("Windows Default".into()));
    for (api, v) in [(Api::FontSmoothing, 1), (Api::FontSmoothingType, 2), (Api::ClientAreaAnimation, 1), (Api::MinMaxAnimation, 1), (Api::DragFullWindows, 1), (Api::MenuAnimation, 1), (Api::DropShadow, 1), (Api::CursorShadow, 1), (Api::MouseSpeed, 10), (Api::MouseAccel, 1), (Api::MouseTrails, 0), (Api::SnapToDefault, 0), (Api::WheelLines, 3), (Api::MouseSonar, 0), (Api::TaskbarAutoHide, 0)] {
        m.put(Target::api(api), d(v));
    }
    m.put(Target::api(Api::Wallpaper), RegValue::String(r"C:\Users\Public\Pictures\Lake at dawn.jpg".into()));
    m.put(Target::api(Api::LockScreenImage), RegValue::String(r"C:\Users\Public\Pictures\Hills.jpg".into()));
    m.read_only = true;
    m
}

/// A short invented history.
pub fn journal() -> Journal {
    use crate::engine::{Change, Outcome};
    let mut j = Journal::default();
    let ch = |setting: &str, title: &str, from: &str, to: &str, t: Target, before: u32, after: u32| Outcome {
        change: Change { setting: setting.into(), title: title.into(), from: from.into(), to: to.into(), to_key: String::new(), target: t, before: Some(d(before)), after: Some(d(after)) },
        error: None,
        altered: false,
    };
    let day = 86_400;
    let base = 1_797_000_000;
    j.record(
        "Applied 2 changes",
        &[
            ch("explorer.ext", "Show file name extensions", "Hide", "Show", Target::hkcu(ADV, "HideFileExt"), 1, 0),
            ch("theme.system", "Windows mode: light or dark", "Light", "Dark", Target::hkcu(PERS, "SystemUsesLightTheme"), 1, 0),
        ],
        base,
    );
    j.record("Applied 1 change", &[ch("theme.accent", "Accent colour", "Blue (Windows default) #0078d4", "Violet #744da9", Target::hkcu(crate::accent::ACCENT, "AccentColorMenu"), 0xffd47800, crate::accent::abgr([0x74, 0x4d, 0xa9]))], base + day);
    j.record(
        "Profile: Clean taskbar",
        &[
            ch("taskbar.widgets", "Widgets button", "On", "Off", Target::hkcu(ADV, "TaskbarDa"), 1, 0),
            ch("start.tips", "Tips, shortcuts and new apps in Recommended", "On", "Off", Target::hkcu(ADV, "Start_IrisRecommendations"), 1, 0),
        ],
        base + 2 * day,
    );
    // The widgets change was undone later.
    let ids = j.ids_of_setting("taskbar.widgets");
    let steps = j.undo_plan(&ids);
    j.commit_undo(&steps, |_| true);
    j
}

/// The changes staged for the `review` screenshot.
pub fn staged() -> Vec<(&'static str, &'static str)> {
    vec![("taskbar.align", "left"), ("theme.apps", "dark"), ("explorer.classic_menu", "classic"), ("taskbar.seconds", "on"), ("theme.accent_titlebars", "on")]
}
