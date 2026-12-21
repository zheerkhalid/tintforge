//! Where TintForge keeps its files.
//!
//! - `TINTFORGE_HOME` wins (tests use it).
//! - A file named `portable` next to the EXE keeps everything in `data\` beside it.
//! - Otherwise `%APPDATA%\TintForge`.
//!
//! Files: `journal.json` (the history, with every value TintForge replaced),
//! `settings.json` (TintForge's own look), `pictures\` (copies of wallpapers
//! and lock screen pictures that undo may need).

use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    if let Some(h) = std::env::var_os("TINTFORGE_HOME") {
        return PathBuf::from(h);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("portable").is_file() {
                return dir.join("data");
            }
        }
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("TintForge")
}

pub fn settings_file() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn snapshots_dir() -> PathBuf {
    data_dir().join("pictures")
}

/// Writes a file through a temporary file and a rename, so a crash never leaves half a file.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}
