//! The one place TintForge reads and changes Windows, behind a trait.
//!
//! [`crate::registry::RegistrySystem`] talks to the real registry and the
//! Windows APIs, or (for the tests and `--selftest`) to a sandbox key under
//! `HKCU\Software\TintForgeTest` where every value lands instead.
//! [`MemorySystem`] keeps everything in memory: `--demo` and the unit tests use it.

use crate::model::{Hive, Refresh, RegValue, Snap, Target};
use std::collections::{BTreeMap, BTreeSet};

pub type Res<T> = Result<T, String>;

pub trait System {
    /// The current value of a target; `Ok(None)` when it does not exist.
    fn get(&self, target: &Target) -> Res<Snap>;
    /// Writes a value (`None` deletes it).
    fn set(&mut self, target: &Target, value: &Snap) -> Res<()>;
    /// Every value of a registry key (used for the list of pointer schemes).
    fn values(&self, hive: Hive, path: &str) -> Res<Vec<(String, RegValue)>>;
    /// Tells Windows about changes.
    fn refresh(&mut self, what: Refresh) -> Res<()>;
    /// The Windows build number (19045, 22631, 26100, ...).
    fn build(&self) -> u32;
    /// Whether this process may write HKEY_LOCAL_MACHINE.
    fn is_admin(&self) -> bool;
    /// Called with the value a change is about to replace. For pictures it
    /// keeps a copy of the file (Windows may overwrite it), and returns the
    /// value that undo should put back.
    fn preserve(&mut self, _target: &Target, before: &Snap) -> Snap {
        before.clone()
    }
}

/// Everything kept in memory: for `--demo` and the unit tests.
#[derive(Clone, Debug, Default)]
pub struct MemorySystem {
    /// Normalised target -> (name as written, value).
    pub vals: BTreeMap<Target, (String, RegValue)>,
    pub build: u32,
    pub admin: bool,
    /// Refreshes asked for, in order.
    pub refreshed: Vec<Refresh>,
    /// Value names (lower case) whose writes fail, to test error handling.
    pub fail: BTreeSet<String>,
    pub writes: usize,
    /// When set, every write fails (the demo).
    pub read_only: bool,
}

/// Registry paths and names compare without case.
pub fn norm(t: &Target) -> Target {
    match t {
        Target::Reg { hive, path, name } => Target::Reg { hive: *hive, path: path.to_lowercase(), name: name.to_lowercase() },
        Target::Key { hive, path, sub } => Target::Key { hive: *hive, path: path.to_lowercase(), sub: sub.to_lowercase() },
        Target::Api { .. } => t.clone(),
    }
}

impl MemorySystem {
    pub fn new(build: u32) -> Self {
        MemorySystem { build, admin: false, ..Default::default() }
    }

    pub fn put(&mut self, t: Target, v: RegValue) {
        let name = Self::orig_name(&t);
        self.vals.insert(norm(&t), (name, v));
    }

    fn orig_name(t: &Target) -> String {
        match t {
            Target::Reg { name, .. } => name.clone(),
            Target::Key { sub, .. } => sub.clone(),
            Target::Api { api } => api.name().to_string(),
        }
    }

    fn name_of(t: &Target) -> String {
        match t {
            Target::Reg { name, .. } => name.to_lowercase(),
            Target::Key { sub, .. } => sub.to_lowercase(),
            Target::Api { api } => api.name().to_lowercase(),
        }
    }
}

impl System for MemorySystem {
    fn get(&self, target: &Target) -> Res<Snap> {
        match (self.vals.get(&norm(target)), target) {
            (Some((_, v)), _) => Ok(Some(v.clone())),
            // API values always have a value in Windows; start from the defaults.
            (None, Target::Api { api }) => Ok(crate::registry::api_default(*api)),
            (None, _) => Ok(None),
        }
    }

    fn set(&mut self, target: &Target, value: &Snap) -> Res<()> {
        if self.read_only {
            return Err("demo mode: nothing is changed".into());
        }
        if self.fail.contains(&Self::name_of(target)) {
            return Err(format!("simulated failure for {}", target.describe()));
        }
        if target.needs_admin() && !self.admin {
            return Err("needs administrator rights".into());
        }
        match value {
            Some(v) => {
                self.vals.insert(norm(target), (Self::orig_name(target), v.clone()));
            }
            None => {
                self.vals.remove(&norm(target));
            }
        }
        self.writes += 1;
        Ok(())
    }

    fn values(&self, hive: Hive, path: &str) -> Res<Vec<(String, RegValue)>> {
        let p = path.to_lowercase();
        Ok(self
            .vals
            .iter()
            .filter_map(|(t, (orig, v))| match t {
                Target::Reg { hive: h, path, .. } if *h == hive && *path == p => Some((orig.clone(), v.clone())),
                _ => None,
            })
            .collect())
    }

    fn refresh(&mut self, what: Refresh) -> Res<()> {
        self.refreshed.push(what);
        Ok(())
    }

    fn build(&self) -> u32 {
        self.build
    }

    fn is_admin(&self) -> bool {
        self.admin
    }
}
