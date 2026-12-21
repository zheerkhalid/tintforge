//! `--selftest`: applies and undoes every option against a sandbox registry
//! key (`HKCU\Software\TintForgeTest\selftest-<pid>`), checks that undo puts
//! every value back exactly, then deletes the sandbox. The real Windows
//! settings are never read or changed (pointer schemes are seeded into the
//! sandbox too).

use crate::backend::System;
use crate::catalog;
use crate::engine;
use crate::journal::Journal;
use crate::model::{snap_same, Kind, Setting, Snap, Target};
use crate::ops;
use crate::registry::RegistrySystem;

/// A choice key different from the current one, valid on this build.
pub fn other_key(sys: &dyn System, s: &Setting) -> Option<String> {
    let cur = engine::current(sys, s).key;
    match &s.kind {
        Kind::Choices(_) => engine::choices_for(s, sys.build()).into_iter().map(|c| c.key.clone()).find(|k| Some(k) != cur.as_ref()),
        Kind::Accent => Some(if cur.as_deref() == Some("#e81123") { "#10893e" } else { "#e81123" }.into()),
        Kind::Wallpaper | Kind::LockImage => Some(r"D:\pictures\selftest.png".into()),
        Kind::Schedule => Some(if cur.as_deref() == Some("07:00-19:00") { "off" } else { "07:00-19:00" }.into()),
    }
}

fn snapshot(sys: &dyn System, catalog: &[Setting]) -> Vec<(Target, Snap)> {
    let mut all = Vec::new();
    for s in catalog {
        all.extend(engine::current(sys, s).raw);
    }
    all
}

/// For every option that applies: stage another choice, apply it, check it
/// reads back, then undo it and check every value is as before. Finally
/// applies everything at once and uses "Restore everything".
pub fn round_trip_all(sys: &mut dyn System) -> Result<usize, String> {
    let catalog = catalog::build(sys);
    let mut journal = Journal::default();
    let start = snapshot(sys, &catalog);
    let build = sys.build();
    let mut n = 0;
    for s in catalog.iter().filter(|s| engine::applies(s, build)) {
        let Some(key) = other_key(sys, s) else { continue };
        let before = snapshot(sys, &catalog);
        let changes = engine::plan(sys, s, &key).map_err(|e| format!("{}: {e}", s.id))?;
        if changes.is_empty() {
            return Err(format!("{}: no changes planned for {key}", s.id));
        }
        let done = ops::apply(sys, &catalog, &mut journal, &changes, "selftest");
        if !done.errors().is_empty() {
            return Err(format!("{}: {}", s.id, done.errors().join("; ")));
        }
        let now = engine::current(sys, s);
        if now.key.as_deref() != Some(key.as_str()) {
            return Err(format!("{}: reads {:?} after applying {key}", s.id, now.key));
        }
        let ids = journal.ids_of_setting(s.id);
        let undone = ops::undo(sys, &catalog, &mut journal, &ids);
        if !undone.errors().is_empty() {
            return Err(format!("{} undo: {}", s.id, undone.errors().join("; ")));
        }
        let after = snapshot(sys, &catalog);
        for ((t, a), (_, b)) in before.iter().zip(after.iter()) {
            if !snap_same(a, b) {
                return Err(format!("{}: undo left {} as {:?}, it was {:?}", s.id, t.describe(), b, a));
            }
        }
        n += 1;
    }
    // Everything at once, then "Restore everything I changed".
    let mut all = Vec::new();
    for s in catalog.iter().filter(|s| engine::applies(s, build)) {
        if let Some(k) = other_key(sys, s) {
            all.extend(engine::plan(sys, s, &k).map_err(|e| format!("{}: {e}", s.id))?);
        }
    }
    let done = ops::apply(sys, &catalog, &mut journal, &all, "selftest: all");
    if !done.errors().is_empty() {
        return Err(done.errors().join("; "));
    }
    let ids = journal.ids_all();
    let undone = ops::undo(sys, &catalog, &mut journal, &ids);
    if !undone.errors().is_empty() {
        return Err(undone.errors().join("; "));
    }
    let end = snapshot(sys, &catalog);
    for ((t, a), (_, b)) in start.iter().zip(end.iter()) {
        if !snap_same(a, b) {
            return Err(format!("restore everything left {} as {:?}, it was {:?}", t.describe(), b, a));
        }
    }
    if journal.active().count() != 0 {
        return Err("history still has open entries after restoring everything".into());
    }
    Ok(n)
}

pub fn run() -> i32 {
    println!("TintForge {} self-test (sandbox registry only)", env!("CARGO_PKG_VERSION"));
    let mut failed = 0;
    for build in [19045u32, 22631, 26100, 26300] {
        let root = format!(r"{}\selftest-{}-{build}", crate::registry::SANDBOX_BASE, std::process::id());
        let mut sys = match RegistrySystem::sandbox(&root, build) {
            Ok(s) => s,
            Err(e) => {
                println!("  FAIL  sandbox: {e}");
                return 1;
            }
        };
        crate::demo::seed_schemes(&mut |t, v| {
            let _ = sys.set(&t, &Some(v));
        });
        let r = round_trip_all(&mut sys);
        let _ = sys.delete_sandbox();
        match r {
            Ok(n) => println!("  ok    build {build}: {n} options applied, read back and undone"),
            Err(e) => {
                failed += 1;
                println!("  FAIL  build {build}: {e}");
            }
        }
    }
    RegistrySystem::delete_sandbox_base();
    let tests: [(&str, fn() -> bool); 2] = [("accent colour layouts", || crate::accent::parse("#0078d4").map(crate::accent::abgr) == Some(0xffd47800)), ("schedule times", || crate::schedule::light_now(420, 1140, 600) && !crate::schedule::light_now(420, 1140, 1200))];
    for (name, f) in tests {
        if f() {
            println!("  ok    {name}");
        } else {
            failed += 1;
            println!("  FAIL  {name}");
        }
    }
    if failed == 0 {
        println!("All checks passed. The sandbox key was deleted.");
        0
    } else {
        println!("{failed} check(s) failed.");
        1
    }
}
