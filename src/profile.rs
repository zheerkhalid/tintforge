//! Profiles: a look saved to a file (option id -> choice key), and the
//! built-in starting points. Loading a profile only stages its changes; the
//! user reviews them before anything is applied.

use crate::backend::System;
use crate::engine;
use crate::model::{Kind, Setting};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const APP: &str = "TintForge";
pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub app: String,
    pub format: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The Windows build it was saved on (information only).
    #[serde(default)]
    pub windows_build: u32,
    pub options: BTreeMap<String, String>,
}

impl Profile {
    pub fn new(name: &str, description: &str, options: &[(&str, &str)]) -> Profile {
        Profile { app: APP.into(), format: FORMAT, name: name.into(), description: description.into(), windows_build: 0, options: options.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Result<Profile, String> {
        let p: Profile = serde_json::from_str(text).map_err(|e| format!("this is not a TintForge profile ({e})"))?;
        if p.app != APP {
            return Err("this is not a TintForge profile".into());
        }
        if p.format > FORMAT {
            return Err("this profile was made by a newer TintForge; update TintForge to load it".into());
        }
        Ok(p)
    }

    /// (option id, choice key) pairs, for [`engine::plan_many`].
    pub fn wanted(&self) -> Vec<(String, String)> {
        self.options.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

/// The current look of this PC as a profile. Options that are set another
/// way (no matching choice), and pictures, are left out unless
/// `include_pictures` is set (a picture path only works on this PC).
pub fn export(sys: &dyn System, catalog: &[Setting], name: &str, include_pictures: bool) -> Profile {
    let mut options = BTreeMap::new();
    for s in catalog.iter().filter(|s| engine::applies(s, sys.build())) {
        if matches!(s.kind, Kind::Wallpaper | Kind::LockImage) && !include_pictures {
            continue;
        }
        if let Some(k) = engine::current(sys, s).key {
            if matches!(s.kind, Kind::Wallpaper | Kind::LockImage) && k.is_empty() {
                continue;
            }
            options.insert(s.id.to_string(), k);
        }
    }
    Profile { app: APP.into(), format: FORMAT, name: name.into(), description: String::new(), windows_build: sys.build(), options }
}

/// Every option back to the Windows default for this build (pictures and the schedule left alone).
pub fn windows_defaults(catalog: &[Setting], build: u32) -> Profile {
    let opts: BTreeMap<String, String> = catalog
        .iter()
        .filter(|s| engine::applies(s, build) && matches!(s.kind, Kind::Choices(_) | Kind::Accent) && !s.default.is_empty())
        .map(|s| (s.id.to_string(), s.default.clone()))
        .collect();
    Profile { app: APP.into(), format: FORMAT, name: "Windows defaults".into(), description: "Every option TintForge knows back to how Windows comes. Pictures are left alone.".into(), windows_build: build, options: opts }
}

/// Built-in starting points. Options that do not exist on this PC are skipped when staged.
pub fn presets() -> Vec<Profile> {
    vec![
        Profile::new(
            "Calm dark",
            "Dark everywhere, solid surfaces and no motion. Easy on the eyes at night.",
            &[("theme.apps", "dark"), ("theme.system", "dark"), ("theme.transparency", "off"), ("theme.accent_titlebars", "on"), ("fx.animations", "off"), ("fx.minmax", "off"), ("fx.menu", "off")],
        ),
        Profile::new(
            "Classic feel",
            "Start on the left, the full right-click menu, This PC first and every window on its own taskbar button.",
            &[("taskbar.align", "left"), ("explorer.classic_menu", "classic"), ("explorer.launchto", "thispc"), ("explorer.ext", "show"), ("taskbar.combine", "never"), ("desktop.thispc", "show")],
        ),
        Profile::new(
            "Clean taskbar",
            "Only your apps, Start and the clock on the taskbar, and no tips in Start.",
            &[("taskbar.search", "icon"), ("taskbar.taskview", "off"), ("taskbar.widgets", "off"), ("taskbar.chat", "off"), ("taskbar.news", "off"), ("start.tips", "off"), ("start.account", "off"), ("start.suggestions10", "off")],
        ),
        Profile::new(
            "Power user",
            "See everything: extensions, hidden files, full paths, seconds and End task.",
            &[("explorer.ext", "show"), ("explorer.hidden", "show"), ("explorer.compact", "on"), ("explorer.fullpath", "on"), ("taskbar.seconds", "on"), ("taskbar.endtask", "on"), ("explorer.launchto", "thispc")],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip_and_checks() {
        let p = Profile::new("Mine", "", &[("taskbar.align", "left")]);
        let back = Profile::from_json(&p.to_json()).unwrap();
        assert_eq!(back, p);
        assert!(Profile::from_json("{}").is_err());
        assert!(Profile::from_json(&p.to_json().replace("TintForge", "Other")).is_err());
        let mut newer = p.clone();
        newer.format = 99;
        assert!(Profile::from_json(&newer.to_json()).is_err());
    }
}
