//! Reading where each option stands, planning the changes for a choice,
//! carrying them out and telling Windows about them.
//!
//! Nothing here knows whether it talks to the real PC, the sandbox registry
//! or memory: it all goes through [`System`].

use crate::accent;
use crate::backend::{Res, System};
use crate::model::*;
use crate::schedule;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Whether an option works on this build.
pub fn applies(s: &Setting, build: u32) -> bool {
    s.builds.ok(build)
}

/// The choices of an option that work on this build.
pub fn choices_for(s: &Setting, build: u32) -> Vec<&Choice> {
    s.choices().iter().filter(|c| c.builds.ok(build)).collect()
}

/// Where an option stands now.
#[derive(Clone, Debug, PartialEq)]
pub struct Current {
    /// The choice key, or `None` when the values match no choice
    /// (set by hand or by another tool).
    pub key: Option<String>,
    pub label: String,
    /// The raw values that were read.
    pub raw: Vec<(Target, Snap)>,
    pub error: Option<String>,
}

fn read_all(sys: &dyn System, targets: &[Target]) -> (Vec<(Target, Snap)>, Option<String>) {
    let mut raw = Vec::new();
    let mut error = None;
    for t in targets {
        match sys.get(t) {
            Ok(v) => raw.push((t.clone(), v)),
            Err(e) => {
                error.get_or_insert(e);
                raw.push((t.clone(), None));
            }
        }
    }
    (raw, error)
}

fn targets_of(s: &Setting) -> Vec<Target> {
    match &s.kind {
        Kind::Choices(c) => {
            let mut set: Vec<Target> = Vec::new();
            for ch in c {
                for w in &ch.writes {
                    if !set.contains(&w.target) {
                        set.push(w.target.clone());
                    }
                }
            }
            set
        }
        Kind::Accent => vec![Target::hkcu(accent::DESK, "AutoColorization"), Target::hkcu(accent::ACCENT, "AccentColorMenu")],
        Kind::Wallpaper => vec![Target::api(Api::Wallpaper)],
        Kind::LockImage => vec![Target::api(Api::LockScreenImage)],
        Kind::Schedule => vec![Target::api(Api::AutoThemeTask)],
    }
}

/// Reads an option.
pub fn current(sys: &dyn System, s: &Setting) -> Current {
    let (raw, error) = read_all(sys, &targets_of(s));
    let get = |t: &Target| raw.iter().find(|(x, _)| x == t).and_then(|(_, v)| v.clone());
    let key: Option<String> = match &s.kind {
        Kind::Choices(choices) => {
            if s.id == "mouse.scheme" {
                // Windows writes the scheme's paths in more than one spelling;
                // the scheme name is what counts.
                let name = get(&Target::hkcu(crate::catalog::CURSORS, ""));
                match name.as_ref().and_then(|n| n.as_str()) {
                    // Another name for the same pointers (Windows itself says
                    // "Windows Aero" for its default): compare the files.
                    Some(n) if !n.is_empty() => choices
                        .iter()
                        .find(|c| c.key.eq_ignore_ascii_case(n))
                        .or_else(|| choices.iter().find(|c| crate::catalog::same_pointers(c, &get)))
                        .map(|c| c.key.clone()),
                    _ => Some("Windows Default".to_string()).filter(|k| choices.iter().any(|c| &c.key == k)),
                }
            } else if s.id == "mouse.trails" {
                // 0 and 1 are off; any other number is the length of the trail.
                let n = get(&Target::api(Api::MouseTrails)).and_then(|v| v.as_u32()).unwrap_or(0);
                Some(if n > 1 { "on" } else { "off" }.to_string())
            } else {
                choices.iter().find(|c| c.writes.iter().all(|w| w.matches(&get(&w.target)))).map(|c| c.key.clone())
            }
        }
        Kind::Accent => {
            let auto = get(&Target::hkcu(accent::DESK, "AutoColorization")).and_then(|v| v.as_u32());
            let menu = get(&Target::hkcu(accent::ACCENT, "AccentColorMenu")).and_then(|v| v.as_u32());
            Some(accent::key_from(auto, menu))
        }
        Kind::Wallpaper => Some(get(&Target::api(Api::Wallpaper)).and_then(|v| v.as_str().map(String::from)).unwrap_or_default()),
        Kind::LockImage => Some(get(&Target::api(Api::LockScreenImage)).and_then(|v| v.as_str().map(String::from)).unwrap_or_default()),
        Kind::Schedule => Some(get(&Target::api(Api::AutoThemeTask)).and_then(|v| v.as_str().map(String::from)).unwrap_or_else(|| "off".into())),
    };
    let label = match &key {
        Some(k) => label_for(s, k),
        None => {
            let n = raw.first().and_then(|(_, v)| v.as_ref()).and_then(|v| v.as_u32());
            match (s.id, n) {
                ("mouse.speed", Some(n)) => format!("Custom ({n} of 20)"),
                ("mouse.wheel", Some(0)) => "Off (0 lines)".to_string(),
                ("mouse.wheel", Some(n)) => format!("Custom ({n} lines)"),
                _ => "Set another way".to_string(),
            }
        }
    };
    Current { key, label, raw, error }
}

/// The words for a choice key.
pub fn label_for(s: &Setting, key: &str) -> String {
    match &s.kind {
        Kind::Choices(c) => c.iter().find(|c| c.key == key).map(|c| c.label.clone()).unwrap_or_else(|| key.to_string()),
        Kind::Accent => accent::label(key),
        Kind::Wallpaper | Kind::LockImage => {
            if key.is_empty() {
                "None".into()
            } else {
                file_name(key)
            }
        }
        Kind::Schedule => match schedule::parse(key) {
            Some((l, d)) => format!("Light from {}, dark from {}", schedule::hm(l), schedule::hm(d)),
            None => "Off".into(),
        },
    }
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

pub const PICTURE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "bmp", "jfif"];

pub fn is_picture(path: &str) -> bool {
    let p = path.to_lowercase();
    PICTURE_EXTENSIONS.iter().any(|e| p.ends_with(&format!(".{e}")))
}

/// The values a choice writes, or an error when the key is not valid for
/// this option on this build.
pub fn writes_for(s: &Setting, key: &str, build: u32) -> Res<Vec<W>> {
    if !applies(s, build) {
        return Err(format!("\"{}\" is not available on this version of Windows ({})", s.title, s.builds.describe()));
    }
    match &s.kind {
        Kind::Choices(c) => {
            let ch = c.iter().find(|c| c.key == key).ok_or_else(|| format!("\"{}\" has no choice \"{key}\"", s.title))?;
            if !ch.builds.ok(build) {
                return Err(format!("\"{}\" is not available on this version of Windows ({})", ch.label, ch.builds.describe()));
            }
            Ok(ch.writes.clone())
        }
        Kind::Accent => accent::writes(key).ok_or_else(|| format!("\"{key}\" is not a colour")),
        Kind::Wallpaper | Kind::LockImage => {
            if !is_picture(key) {
                return Err("pick a JPEG, PNG or BMP picture".into());
            }
            let api = if matches!(s.kind, Kind::Wallpaper) { Api::Wallpaper } else { Api::LockScreenImage };
            Ok(vec![W { target: Target::api(api), val: Some(RegValue::String(key.to_string())), implicit: false }])
        }
        Kind::Schedule => {
            let val = if key == "off" {
                None
            } else {
                let (l, d) = schedule::parse(key).ok_or("the times must look like 07:00-19:00")?;
                if l == d {
                    return Err("light and dark need different times".into());
                }
                Some(RegValue::String(schedule::key(l, d)))
            };
            Ok(vec![W { target: Target::api(Api::AutoThemeTask), val, implicit: false }])
        }
    }
}

/// One low-level change: a target, what it is now and what it becomes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub setting: String,
    pub title: String,
    /// The choice label before and after (for the review and the history).
    pub from: String,
    pub to: String,
    /// The choice key it moves to.
    pub to_key: String,
    pub target: Target,
    pub before: Snap,
    pub after: Snap,
}

impl Change {
    pub fn needs_admin(&self) -> bool {
        self.target.needs_admin()
    }
}

/// The changes that move an option to a choice. Values already right are left out.
pub fn plan(sys: &dyn System, s: &Setting, key: &str) -> Res<Vec<Change>> {
    let writes = writes_for(s, key, sys.build())?;
    let cur = current(sys, s);
    if cur.key.as_deref() == Some(key) {
        // Already that way (Windows may spell the values differently, or leave
        // some unset because they mean the same).
        return Ok(Vec::new());
    }
    let to = label_for(s, key);
    let mut out = Vec::new();
    for w in writes {
        let before = sys.get(&w.target)?;
        if snap_same(&before, &w.val) {
            continue;
        }
        out.push(Change { setting: s.id.to_string(), title: s.title.to_string(), from: cur.label.clone(), to: to.clone(), to_key: key.to_string(), target: w.target.clone(), before, after: w.val.clone() });
    }
    Ok(out)
}

/// What happened to one change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub change: Change,
    /// `None` when it worked.
    pub error: Option<String>,
    /// Windows kept another value than the one written (`change.after` is
    /// what it kept): something did change, so it belongs in the history.
    #[serde(default)]
    pub altered: bool,
}

/// Makes the changes one by one. The previous value is read again just
/// before each write (so the history holds the true old value), pictures are
/// preserved, and every write is read back to check Windows kept it.
pub fn execute(sys: &mut dyn System, changes: &[Change]) -> Vec<Outcome> {
    changes
        .iter()
        .map(|c| {
            let mut change = c.clone();
            match sys.get(&c.target) {
                Ok(now) => change.before = now,
                Err(e) => return Outcome { change, error: Some(e), altered: false },
            }
            if snap_same(&change.before, &change.after) {
                return Outcome { change, error: None, altered: false };
            }
            change.before = sys.preserve(&c.target, &change.before);
            if let Err(e) = sys.set(&c.target, &c.after) {
                return Outcome { change, error: Some(e), altered: false };
            }
            let mut altered = false;
            let error = match sys.get(&c.target) {
                Ok(v) if snap_same(&v, &c.after) || verify_lenient(&c.target) => None,
                Ok(v) => {
                    let text = format!("Windows did not keep the new value (it reads back as {})", show_snap(&v));
                    altered = !snap_same(&v, &change.before);
                    change.after = v;
                    Some(text)
                }
                Err(e) => Some(e),
            };
            Outcome { change, error, altered }
        })
        .collect()
}

/// Values Windows stores in its own form (a cached copy of a picture, a
/// rounded speed), so reading them back gives something else.
fn verify_lenient(t: &Target) -> bool {
    matches!(t, Target::Api { api: Api::Wallpaper | Api::LockScreenImage | Api::MouseTrails })
}

/// Runs the automatic refreshes for the options that changed and returns
/// the ones the user has to do (Explorer restart, sign-out).
pub fn refresh(sys: &mut dyn System, catalog: &[Setting], outcomes: &[Outcome]) -> (Vec<Refresh>, Vec<String>) {
    let ids: BTreeSet<&str> = outcomes.iter().filter(|o| o.error.is_none()).map(|o| o.change.setting.as_str()).collect();
    let mut all: BTreeSet<Refresh> = BTreeSet::new();
    for id in ids {
        if let Some(s) = catalog.iter().find(|s| s.id == id) {
            all.extend(s.refresh.iter().copied());
        }
    }
    let mut manual = Vec::new();
    let mut errors = Vec::new();
    for r in all {
        if r.automatic() {
            if let Err(e) = sys.refresh(r) {
                errors.push(e);
            }
        } else {
            manual.push(r);
        }
    }
    (manual, errors)
}

/// The changes to put a profile in place: one entry per option, in catalog order.
pub fn plan_many(sys: &dyn System, catalog: &[Setting], wanted: &[(String, String)]) -> (Vec<Change>, Vec<String>) {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for s in catalog {
        let Some((_, key)) = wanted.iter().find(|(id, _)| id == s.id) else { continue };
        match plan(sys, s, key) {
            Ok(c) => out.extend(c),
            Err(e) => problems.push(format!("{}: {e}", s.title)),
        }
    }
    (out, problems)
}

/// Settings whose changes need administrator rights.
pub fn admin_count(changes: &[Change]) -> usize {
    changes.iter().filter(|c| c.needs_admin()).count()
}
