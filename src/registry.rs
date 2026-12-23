//! [`RegistrySystem`]: the real registry and Windows APIs, or a sandbox.
//!
//! **Live** (`RegistrySystem::live()`): registry values under HKCU (and two
//! HKLM policies), always in the 64-bit view; API values through
//! [`crate::winapi`].
//!
//! **Sandbox** (`RegistrySystem::sandbox(root, build)`): the same code paths
//! for registry values, but every key is moved under
//! `HKCU\<root>\HKCU\...` or `HKCU\<root>\HKLM\...`, API values are kept as
//! registry values under `HKCU\<root>\API`, and refreshes are only recorded.
//! The root must be below `Software\TintForgeTest`. The tests and
//! `--selftest` use it and delete the root when they finish, so nothing of
//! the real PC is read or changed.

use crate::backend::{Res, System};
use crate::model::{Api, Hive, Refresh, RegValue, Snap, Target};
use std::io;
use std::path::PathBuf;
use winreg::enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_64KEY, KEY_WRITE};
use winreg::RegKey;

/// The only place sandboxes may live.
pub const SANDBOX_BASE: &str = r"Software\TintForgeTest";

/// The only key trees TintForge ever deletes (the classic context menu override).
const DELETABLE_KEYS: [&str; 1] = [crate::catalog::CLASSIC_MENU];

pub struct RegistrySystem {
    sandbox: Option<String>,
    build: u32,
    admin: bool,
    /// Refreshes asked for (sandbox only).
    pub refreshed: Vec<Refresh>,
    /// Where copies of pictures are kept for undo.
    pub snapshots: Option<PathBuf>,
}

fn reg_err(e: &io::Error, what: &str) -> String {
    if e.kind() == io::ErrorKind::PermissionDenied {
        format!("{what}: Windows denied access (it may need administrator rights, or Windows protects this value)")
    } else {
        format!("{what}: {e}")
    }
}

fn convert(raw: &winreg::RegValue) -> RegValue {
    match raw.vtype {
        RegType::REG_DWORD if raw.bytes.len() >= 4 => RegValue::Dword(u32::from_le_bytes([raw.bytes[0], raw.bytes[1], raw.bytes[2], raw.bytes[3]])),
        RegType::REG_SZ | RegType::REG_EXPAND_SZ | RegType::REG_MULTI_SZ => {
            let wide: Vec<u16> = raw.bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
            let text = String::from_utf16_lossy(&wide);
            let first = text.split('\0').next().unwrap_or("").to_string();
            if raw.vtype == RegType::REG_EXPAND_SZ {
                RegValue::ExpandString(first)
            } else {
                RegValue::String(first)
            }
        }
        _ => RegValue::Binary(raw.bytes.clone()),
    }
}

fn to_raw(v: &RegValue) -> winreg::RegValue {
    let wide = |s: &str| -> Vec<u8> { s.encode_utf16().chain(std::iter::once(0)).flat_map(|u| u.to_le_bytes()).collect() };
    match v {
        RegValue::Dword(d) => winreg::RegValue { vtype: RegType::REG_DWORD, bytes: d.to_le_bytes().to_vec() },
        RegValue::String(s) => winreg::RegValue { vtype: RegType::REG_SZ, bytes: wide(s) },
        RegValue::ExpandString(s) => winreg::RegValue { vtype: RegType::REG_EXPAND_SZ, bytes: wide(s) },
        RegValue::Binary(b) => winreg::RegValue { vtype: RegType::REG_BINARY, bytes: b.clone() },
    }
}

impl RegistrySystem {
    /// The real PC.
    pub fn live() -> RegistrySystem {
        RegistrySystem { sandbox: None, build: crate::winapi::windows_build(), admin: crate::winapi::is_admin(), refreshed: Vec::new(), snapshots: Some(crate::paths::snapshots_dir()) }
    }

    /// A sandbox under `HKCU\<root>`; `root` must start with `Software\TintForgeTest\`.
    pub fn sandbox(root: &str, build: u32) -> Res<RegistrySystem> {
        let ok = root.len() > SANDBOX_BASE.len() + 1 && root[..SANDBOX_BASE.len()].eq_ignore_ascii_case(SANDBOX_BASE) && root.as_bytes()[SANDBOX_BASE.len()] == b'\\';
        if !ok || root.contains("..") {
            return Err(format!("a sandbox must be below HKCU\\{SANDBOX_BASE}"));
        }
        Ok(RegistrySystem { sandbox: Some(root.to_string()), build, admin: true, refreshed: Vec::new(), snapshots: None })
    }

    pub fn is_sandbox(&self) -> bool {
        self.sandbox.is_some()
    }

    /// Deletes the sandbox root with everything in it.
    pub fn delete_sandbox(&self) -> Res<()> {
        let Some(root) = &self.sandbox else { return Err("not a sandbox".into()) };
        match RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(root) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Deletes `HKCU\Software\TintForgeTest` when it is empty or only holds sandboxes.
    pub fn delete_sandbox_base() {
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(SANDBOX_BASE);
    }

    /// The hive and path a registry target really lives at.
    fn place(&self, hive: Hive, path: &str) -> (RegKey, String, String) {
        match &self.sandbox {
            None => {
                let key = match hive {
                    Hive::CurrentUser => RegKey::predef(HKEY_CURRENT_USER),
                    Hive::LocalMachine => RegKey::predef(HKEY_LOCAL_MACHINE),
                };
                (key, path.to_string(), hive.short().to_string())
            }
            Some(root) => (RegKey::predef(HKEY_CURRENT_USER), format!(r"{root}\{}\{path}", hive.short()), format!(r"HKCU\{root}\{}", hive.short())),
        }
    }

    fn reg_get(&self, hive: Hive, path: &str, name: &str) -> Res<Snap> {
        let (root, full, shown) = self.place(hive, path);
        let what = || format!(r"{shown}\{path} › {name}");
        let key = match root.open_subkey_with_flags(&full, KEY_QUERY_VALUE | KEY_WOW64_64KEY) {
            Ok(k) => k,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(reg_err(&e, &what())),
        };
        match key.get_raw_value(name) {
            Ok(raw) => Ok(Some(convert(&raw))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(reg_err(&e, &what())),
        }
    }

    fn reg_set(&self, hive: Hive, path: &str, name: &str, value: &Snap) -> Res<()> {
        let (root, full, shown) = self.place(hive, path);
        let what = || format!(r"{shown}\{path} › {name}");
        match value {
            Some(v) => {
                let (key, _) = root.create_subkey_with_flags(&full, KEY_WRITE | KEY_WOW64_64KEY).map_err(|e| reg_err(&e, &what()))?;
                key.set_raw_value(name, &to_raw(v)).map_err(|e| reg_err(&e, &what()))
            }
            None => {
                let key = match root.open_subkey_with_flags(&full, KEY_SET_VALUE | KEY_WOW64_64KEY) {
                    Ok(k) => k,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
                    Err(e) => return Err(reg_err(&e, &what())),
                };
                match key.delete_value(name) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(reg_err(&e, &what())),
                }
            }
        }
    }

    fn key_get(&self, hive: Hive, path: &str, sub: &str) -> Res<Snap> {
        let (root, full, _) = self.place(hive, path);
        match root.open_subkey_with_flags(format!(r"{full}\{sub}"), KEY_READ | KEY_WOW64_64KEY) {
            Ok(k) => {
                let v: String = k.get_value("").unwrap_or_default();
                Ok(Some(RegValue::String(v)))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(reg_err(&e, path)),
        }
    }

    fn key_set(&self, hive: Hive, path: &str, sub: &str, value: &Snap) -> Res<()> {
        if !DELETABLE_KEYS.iter().any(|k| k.eq_ignore_ascii_case(path)) {
            return Err(format!("TintForge does not manage the key {path}"));
        }
        let (root, full, _) = self.place(hive, path);
        match value {
            Some(v) => {
                let (k, _) = root.create_subkey_with_flags(format!(r"{full}\{sub}"), KEY_WRITE | KEY_WOW64_64KEY).map_err(|e| reg_err(&e, path))?;
                k.set_value("", &v.as_str().unwrap_or("").to_string()).map_err(|e| reg_err(&e, path))
            }
            None => match root.delete_subkey_all(&full) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(reg_err(&e, path)),
            },
        }
    }

    fn api_path(&self) -> String {
        format!(r"{}\API", self.sandbox.as_deref().unwrap_or(""))
    }
}

impl System for RegistrySystem {
    fn get(&self, target: &Target) -> Res<Snap> {
        match target {
            Target::Reg { hive, path, name } => self.reg_get(*hive, path, name),
            Target::Key { hive, path, sub } => self.key_get(*hive, path, sub),
            Target::Api { api } => {
                if self.sandbox.is_some() {
                    let root = RegKey::predef(HKEY_CURRENT_USER);
                    match root.open_subkey_with_flags(self.api_path(), KEY_QUERY_VALUE) {
                        Ok(k) => match k.get_raw_value(api.name()) {
                            Ok(raw) => Ok(Some(convert(&raw))),
                            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(api_default(*api)),
                            Err(e) => Err(e.to_string()),
                        },
                        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(api_default(*api)),
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    crate::winapi::api_get(*api)
                }
            }
        }
    }

    fn set(&mut self, target: &Target, value: &Snap) -> Res<()> {
        if target.needs_admin() && !self.admin {
            return Err("needs administrator rights: restart TintForge as administrator for this change".into());
        }
        match target {
            Target::Reg { hive, path, name } => self.reg_set(*hive, path, name, value),
            Target::Key { hive, path, sub } => self.key_set(*hive, path, sub, value),
            Target::Api { api } => {
                if self.sandbox.is_some() {
                    let root = RegKey::predef(HKEY_CURRENT_USER);
                    let (k, _) = root.create_subkey(self.api_path()).map_err(|e| e.to_string())?;
                    match value {
                        Some(v) => k.set_raw_value(api.name(), &to_raw(v)).map_err(|e| e.to_string()),
                        None => match k.delete_value(api.name()) {
                            Ok(()) => Ok(()),
                            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                            Err(e) => Err(e.to_string()),
                        },
                    }
                } else {
                    crate::winapi::api_set(*api, value)
                }
            }
        }
    }

    fn values(&self, hive: Hive, path: &str) -> Res<Vec<(String, RegValue)>> {
        let (root, full, _) = self.place(hive, path);
        let key = match root.open_subkey_with_flags(&full, KEY_READ | KEY_WOW64_64KEY) {
            Ok(k) => k,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.to_string()),
        };
        Ok(key.enum_values().filter_map(|r| r.ok()).map(|(n, v)| (n, convert(&v))).collect())
    }

    fn refresh(&mut self, what: Refresh) -> Res<()> {
        if self.sandbox.is_some() {
            self.refreshed.push(what);
            Ok(())
        } else {
            crate::winapi::refresh(what)
        }
    }

    fn build(&self) -> u32 {
        self.build
    }

    fn is_admin(&self) -> bool {
        self.admin
    }

    fn preserve(&mut self, target: &Target, before: &Snap) -> Snap {
        let Target::Api { api: Api::Wallpaper | Api::LockScreenImage } = target else { return before.clone() };
        let (Some(dir), Some(path)) = (&self.snapshots, before.as_ref().and_then(|v| v.as_str())) else { return before.clone() };
        match keep_copy(dir, path) {
            Some(copy) => Some(RegValue::String(copy)),
            None => before.clone(),
        }
    }
}

/// Copies a picture into `dir` with a unique name; returns the copy's path.
pub fn keep_copy(dir: &std::path::Path, path: &str) -> Option<String> {
    let src = std::path::Path::new(path);
    if path.is_empty() || !src.is_file() {
        return None;
    }
    // A file already in the snapshots folder is kept as is.
    if src.parent().is_some_and(|p| p == dir) {
        return Some(path.to_string());
    }
    std::fs::create_dir_all(dir).ok()?;
    let ext = src.extension().and_then(|e| e.to_str()).filter(|e| crate::engine::is_picture(&format!("x.{e}"))).unwrap_or("jpg");
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    // Two pictures within the same millisecond need two names.
    let dest = (stamp..).map(|n| dir.join(format!("picture-{n}.{ext}"))).find(|d| !d.exists())?;
    std::fs::copy(src, &dest).ok()?;
    Some(dest.to_string_lossy().into_owned())
}

/// What an API value reads as in a fresh sandbox (the Windows defaults).
pub fn api_default(api: Api) -> Snap {
    let d = |v: u32| Some(RegValue::Dword(v));
    match api {
        Api::FontSmoothing => d(1),
        Api::FontSmoothingType => d(2),
        Api::ClientAreaAnimation | Api::MinMaxAnimation | Api::DragFullWindows | Api::MenuAnimation | Api::DropShadow | Api::CursorShadow | Api::MouseAccel => d(1),
        Api::MouseSpeed => d(10),
        Api::MouseTrails | Api::SnapToDefault | Api::MouseSonar | Api::TaskbarAutoHide => d(0),
        Api::WheelLines => d(3),
        Api::Wallpaper | Api::LockScreenImage | Api::AutoThemeTask => None,
    }
}
