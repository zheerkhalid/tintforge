//! Apply and undo against the real Windows registry API, but inside a
//! sandbox root: every key lands under HKCU\Software\TintForgeTest\<test>,
//! which each test deletes when it finishes (also when it fails). The real
//! appearance keys are never opened for writing.

use tintforge::backend::System;
use tintforge::catalog;
use tintforge::engine;
use tintforge::journal::Journal;
use tintforge::model::{Api, Hive, RegValue, Target};
use tintforge::ops;
use tintforge::registry::{RegistrySystem, SANDBOX_BASE};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;

/// A sandbox that deletes itself.
struct Sandbox {
    sys: RegistrySystem,
    root: String,
}

impl Sandbox {
    fn new(name: &str, build: u32) -> Sandbox {
        let root = format!(r"{SANDBOX_BASE}\{name}-{}", std::process::id());
        let mut sys = RegistrySystem::sandbox(&root, build).expect("sandbox");
        tintforge::demo::seed_schemes(&mut |t, v| sys.set(&t, &Some(v)).expect("seed"));
        Sandbox { sys, root }
    }

    fn key_exists(&self, sub: &str) -> bool {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(format!(r"{}\{sub}", self.root), KEY_READ).is_ok()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = self.sys.delete_sandbox();
        // Remove the base key too when no other test still uses it.
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(SANDBOX_BASE) {
            if k.enum_keys().count() == 0 {
                let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey(SANDBOX_BASE);
            }
        }
    }
}

#[test]
fn sandbox_roots_must_stay_under_the_test_key() {
    assert!(RegistrySystem::sandbox(r"Software\Microsoft\Windows", 26100).is_err());
    assert!(RegistrySystem::sandbox(SANDBOX_BASE, 26100).is_err());
    assert!(RegistrySystem::sandbox(r"Software\TintForgeTestX\a", 26100).is_err());
    assert!(RegistrySystem::sandbox(r"Software\TintForgeTest\..\..\Microsoft", 26100).is_err());
    assert!(RegistrySystem::sandbox(r"Software\TintForgeTest\ok", 26100).is_ok());
}

#[test]
fn every_option_applies_reads_back_and_undoes_on_windows_10() {
    let mut sb = Sandbox::new("w10", 19045);
    let n = tintforge::selftest::round_trip_all(&mut sb.sys).expect("round trip");
    assert!(n >= 45, "{n} options");
}

#[test]
fn every_option_applies_reads_back_and_undoes_on_windows_11_23h2() {
    let mut sb = Sandbox::new("w11-23h2", 22631);
    let n = tintforge::selftest::round_trip_all(&mut sb.sys).expect("round trip");
    assert!(n >= 50, "{n} options");
}

#[test]
fn every_option_applies_reads_back_and_undoes_on_windows_11_24h2() {
    let mut sb = Sandbox::new("w11-24h2", 26100);
    let n = tintforge::selftest::round_trip_all(&mut sb.sys).expect("round trip");
    assert!(n >= 50, "{n} options");
}

#[test]
fn values_land_in_the_sandbox_with_the_right_types_and_refreshes_are_only_recorded() {
    let mut sb = Sandbox::new("types", 26100);
    let cat = catalog::build(&sb.sys);
    let mut j = Journal::default();
    let mut changes = Vec::new();
    for (id, key) in [("theme.accent", "#744da9"), ("explorer.classic_menu", "classic"), ("desktop.wallpaper_fit", "fit"), ("mouse.scheme", "Windows Black"), ("lock.acrylic", "on"), ("fx.fonts", "standard")] {
        changes.extend(engine::plan(&sb.sys, catalog::find(&cat, id).unwrap(), key).unwrap());
    }
    let done = ops::apply(&mut sb.sys, &cat, &mut j, &changes, "t");
    assert!(done.errors().is_empty(), "{:?}", done.errors());
    // DWORD, binary, REG_SZ and REG_EXPAND_SZ values as Windows expects them.
    let hk = RegKey::predef(HKEY_CURRENT_USER);
    let accent = hk.open_subkey(format!(r"{}\HKCU\{}", sb.root, tintforge::accent::ACCENT)).unwrap();
    assert_eq!(accent.get_raw_value("AccentPalette").unwrap().bytes.len(), 32);
    assert_eq!(accent.get_raw_value("AccentPalette").unwrap().vtype, winreg::enums::RegType::REG_BINARY);
    let menu: u32 = accent.get_value("AccentColorMenu").unwrap();
    assert_eq!(menu, 0xffa94d74);
    let desk = hk.open_subkey(format!(r"{}\HKCU\{}", sb.root, catalog::DESK)).unwrap();
    let style: String = desk.get_value("WallpaperStyle").unwrap();
    assert_eq!(style, "6");
    let cursors = hk.open_subkey(format!(r"{}\HKCU\{}", sb.root, catalog::CURSORS)).unwrap();
    assert_eq!(cursors.get_raw_value("Arrow").unwrap().vtype, winreg::enums::RegType::REG_EXPAND_SZ);
    let name: String = cursors.get_value("").unwrap();
    assert_eq!(name, "Windows Black");
    // The classic menu override is a key with an empty default value.
    assert!(sb.key_exists(&format!(r"HKCU\{}\InprocServer32", catalog::CLASSIC_MENU)));
    // The HKLM policy went to the sandbox's HKLM branch.
    assert!(sb.key_exists(&format!(r"HKLM\{}", catalog::POLICY_SYSTEM)));
    // API values live under API, nothing was sent to Windows.
    assert_eq!(sb.sys.get(&Target::api(Api::FontSmoothingType)).unwrap(), Some(RegValue::Dword(1)));
    assert!(sb.sys.refreshed.contains(&tintforge::model::Refresh::Cursors));
    // Undo removes the override key again and restores everything.
    let all = j.ids_all();
    let u = ops::undo(&mut sb.sys, &cat, &mut j, &all);
    assert!(u.errors().is_empty(), "{:?}", u.errors());
    assert!(!sb.key_exists(r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}"));
    assert_eq!(sb.sys.get(&Target::reg(Hive::LocalMachine, catalog::POLICY_SYSTEM, "DisableAcrylicBackgroundOnLogon")).unwrap(), None);
    assert_eq!(sb.sys.get(&Target::hkcu(catalog::CURSORS, "Arrow")).unwrap(), None);
}

#[test]
fn only_the_classic_menu_key_may_be_deleted() {
    let mut sb = Sandbox::new("keys", 26100);
    let t = Target::Key { hive: Hive::CurrentUser, path: r"Software\Microsoft\Windows".into(), sub: "x".into() };
    assert!(sb.sys.set(&t, &None).is_err());
}

#[test]
fn history_survives_a_restart_and_undo_still_works() {
    let mut sb = Sandbox::new("journal", 22631);
    let cat = catalog::build(&sb.sys);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tintforge-test-{}", std::process::id()));
    let mut j = Journal::default();
    let c = engine::plan(&sb.sys, catalog::find(&cat, "explorer.hidden").unwrap(), "show").unwrap();
    ops::apply(&mut sb.sys, &cat, &mut j, &c, "Applied 1 change");
    j.save(&dir).unwrap();
    let mut back = Journal::load(&dir).unwrap();
    assert_eq!(back, j);
    let ids = back.ids_all();
    ops::undo(&mut sb.sys, &cat, &mut back, &ids);
    assert_eq!(engine::current(&sb.sys, catalog::find(&cat, "explorer.hidden").unwrap()).key.as_deref(), Some("hide"));
    let _ = std::fs::remove_dir_all(&dir);
}
