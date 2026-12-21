//! TintForge: customize how Windows looks, with a preview of every option
//! before it is applied, a review of every change, and one-click undo.
//!
//! Only supported means are used: the current user's registry values that
//! Windows itself reads, two documented sign-in policies, SystemParametersInfo,
//! SHAppBarMessage, the WinRT lock screen API and Task Scheduler. No code
//! injection, no patched system files.

// Style lints that would make the code harder to read here.
#![allow(clippy::type_complexity, clippy::too_many_arguments, clippy::field_reassign_with_default)]

pub mod accent;
pub mod backend;
pub mod catalog;
pub mod demo;
pub mod engine;
pub mod journal;
pub mod model;
pub mod ops;
pub mod paths;
pub mod prefs;
pub mod profile;
pub mod registry;
pub mod schedule;
pub mod selftest;
pub mod shot;
pub mod ui;
pub mod winapi;

#[cfg(test)]
mod tests;

/// `--auto-theme HH:MM HH:MM`, run by the schedule task: sets app and
/// Windows mode to what is due now. Returns the process exit code.
pub fn run_auto_theme(light: &str, dark: &str) -> i32 {
    use backend::System;
    use model::{Refresh, RegValue, Target};
    let (Some(l), Some(d)) = (schedule::parse_hm(light), schedule::parse_hm(dark)) else {
        eprintln!("--auto-theme needs two times, like --auto-theme 07:00 19:00");
        return 2;
    };
    let want = schedule::light_now(l, d, winapi::local_minutes()) as u32;
    let mut sys = registry::RegistrySystem::live();
    let mut changed = false;
    for name in ["AppsUseLightTheme", "SystemUsesLightTheme"] {
        let t = Target::hkcu(catalog::PERS, name);
        let now = sys.get(&t).ok().flatten().and_then(|v| v.as_u32());
        if now != Some(want) {
            if let Err(e) = sys.set(&t, &Some(RegValue::Dword(want))) {
                eprintln!("{e}");
                return 1;
            }
            changed = true;
        }
    }
    if changed {
        let _ = sys.refresh(Refresh::Theme);
    }
    0
}
