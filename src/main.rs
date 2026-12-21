#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use tintforge::ui::{self, Options};

const HELP: &str = "TintForge - customize how Windows looks, with a preview and undo

Usage: TintForge.exe [options]

  --demo                 Open an invented PC; nothing on this PC is read or changed
  --screenshot <png>     (with --demo) Save a picture of the window and quit
  --view <name>          Page for --screenshot: theme, taskbar, start, explorer,
                         desktop, mouse, effects, lock, preview, review, history,
                         profiles, settings, search
  --light                Light theme (for --screenshot)
  --selftest             Apply and undo every option in a sandbox registry key
                         (HKCU\\Software\\TintForgeTest, deleted afterwards), then quit
  --auto-theme <light> <dark>
                         Switch app and Windows mode to what is due now (used by
                         the light and dark schedule task), e.g. 07:00 19:00
  --home                 Print the data folder and quit
  --version              Print the version and quit
  --help                 Show this text";

fn attach_console() {
    use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
        eprintln!("TintForge stopped because of an internal error{loc}.");
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut options = Options::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => options.demo = true,
            "--light" => options.light = true,
            "--screenshot" => {
                i += 1;
                match args.get(i) {
                    Some(p) => options.screenshot = Some(PathBuf::from(p)),
                    None => fail("--screenshot needs a file name"),
                }
            }
            // Hidden developer flags: open the window over a sandbox registry key
            // (below HKCU\Software\TintForgeTest) as if it were this PC, and
            // pretend to be another Windows build there.
            "--sandbox-root" => {
                i += 1;
                let root = args.get(i).cloned().unwrap_or_default();
                let root = root.strip_prefix(r"HKCU\").or_else(|| root.strip_prefix(r"HKEY_CURRENT_USER\")).unwrap_or(&root).to_string();
                options.sandbox_root = Some(root);
            }
            "--build" => {
                i += 1;
                match args.get(i).and_then(|b| b.parse().ok()) {
                    Some(b) => options.build = Some(b),
                    None => fail("--build needs a build number, like --build 26300"),
                }
            }
            "--view" => {
                i += 1;
                options.view = args.get(i).cloned();
            }
            "--selftest" => {
                attach_console();
                std::process::exit(tintforge::selftest::run());
            }
            "--auto-theme" => {
                let (Some(l), Some(d)) = (args.get(i + 1), args.get(i + 2)) else { fail("--auto-theme needs two times, like --auto-theme 07:00 19:00") };
                std::process::exit(tintforge::run_auto_theme(l, d));
            }
            "--home" => {
                attach_console();
                println!("{}", tintforge::paths::data_dir().display());
                return;
            }
            "--version" | "-V" => {
                attach_console();
                println!("TintForge {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--help" | "-h" | "/?" => {
                attach_console();
                println!("{HELP}");
                return;
            }
            other => fail(&format!("Unknown option: {other}\n\n{HELP}")),
        }
        i += 1;
    }
    if options.build.is_some() && options.sandbox_root.is_none() && !options.demo {
        fail("--build works only with --sandbox-root or --demo.");
    }
    if options.screenshot.is_some() && !options.demo {
        fail("--screenshot works only with --demo, so no real settings appear in pictures.");
    }
    if let Err(e) = ui::run(options) {
        attach_console();
        eprintln!("TintForge could not open its window: {e}");
        std::process::exit(1);
    }
}

fn fail(msg: &str) -> ! {
    attach_console();
    eprintln!("{msg}");
    std::process::exit(2);
}
