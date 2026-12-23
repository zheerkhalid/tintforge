//! Calls into Windows for the live system: SystemParametersInfo,
//! SHAppBarMessage, WM_SETTINGCHANGE broadcasts, the WinRT lock screen API,
//! Task Scheduler (schtasks.exe), Explorer restart and the icon cache.
//!
//! Nothing here runs in `--demo`, `--selftest` or the tests: those use the
//! sandbox or memory systems, which never call these functions.

use crate::backend::Res;
use crate::model::{Api, Refresh, RegValue, Snap};
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Shell::{SHAppBarMessage, SHChangeNotify, ShellExecuteW, ABM_GETSTATE, ABM_SETSTATE, APPBARDATA, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
use windows::Win32::UI::WindowsAndMessaging::*;

const NO_WINDOW: u32 = 0x0800_0000;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn flags() -> SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS {
    SPIF_UPDATEINIFILE | SPIF_SENDCHANGE
}

unsafe fn get_u32(action: SYSTEM_PARAMETERS_INFO_ACTION) -> Res<u32> {
    let mut v: u32 = 0;
    SystemParametersInfoW(action, 0, Some(&mut v as *mut u32 as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).map_err(|e| e.to_string())?;
    Ok(v)
}

/// Value passed in uiParam.
unsafe fn set_ui(action: SYSTEM_PARAMETERS_INFO_ACTION, v: u32) -> Res<()> {
    SystemParametersInfoW(action, v, None, flags()).map_err(|e| e.to_string())
}

/// Value passed as the pvParam pointer itself.
unsafe fn set_pv(action: SYSTEM_PARAMETERS_INFO_ACTION, v: u32) -> Res<()> {
    SystemParametersInfoW(action, 0, Some(v as usize as *mut _), flags()).map_err(|e| e.to_string())
}

fn dw(v: u32) -> Snap {
    Some(RegValue::Dword(v))
}

fn num(v: &Snap) -> Res<u32> {
    v.as_ref().and_then(|v| v.as_u32()).ok_or_else(|| "this setting needs a number".to_string())
}

fn taskbar() -> HWND {
    unsafe { FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()).unwrap_or_default() }
}

pub fn api_get(api: Api) -> Res<Snap> {
    unsafe {
        Ok(match api {
            Api::FontSmoothing => dw(get_u32(SPI_GETFONTSMOOTHING)? & 1),
            Api::FontSmoothingType => dw(get_u32(SPI_GETFONTSMOOTHINGTYPE)?),
            Api::ClientAreaAnimation => dw(get_u32(SPI_GETCLIENTAREAANIMATION)? & 1),
            Api::DragFullWindows => dw(get_u32(SPI_GETDRAGFULLWINDOWS)? & 1),
            Api::MenuAnimation => dw(get_u32(SPI_GETMENUANIMATION)? & 1),
            Api::DropShadow => dw(get_u32(SPI_GETDROPSHADOW)? & 1),
            Api::CursorShadow => dw(get_u32(SPI_GETCURSORSHADOW)? & 1),
            Api::MouseSpeed => dw(get_u32(SPI_GETMOUSESPEED)?),
            Api::MouseTrails => dw(get_u32(SPI_GETMOUSETRAILS)?),
            Api::SnapToDefault => dw(get_u32(SPI_GETSNAPTODEFBUTTON)? & 1),
            Api::WheelLines => dw(get_u32(SPI_GETWHEELSCROLLLINES)?),
            Api::MouseSonar => dw(get_u32(SPI_GETMOUSESONAR)? & 1),
            Api::MinMaxAnimation => {
                let mut ai = ANIMATIONINFO { cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32, iMinAnimate: 0 };
                SystemParametersInfoW(SPI_GETANIMATION, ai.cbSize, Some(&mut ai as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).map_err(|e| e.to_string())?;
                dw((ai.iMinAnimate != 0) as u32)
            }
            Api::MouseAccel => {
                let mut m = [0i32; 3];
                SystemParametersInfoW(SPI_GETMOUSE, 0, Some(m.as_mut_ptr() as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).map_err(|e| e.to_string())?;
                dw((m[2] != 0) as u32)
            }
            Api::Wallpaper => {
                let mut buf = [0u16; 1024];
                SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, Some(buf.as_mut_ptr() as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).map_err(|e| e.to_string())?;
                let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                let s = String::from_utf16_lossy(&buf[..n]);
                if s.is_empty() {
                    None
                } else {
                    Some(RegValue::String(s))
                }
            }
            Api::TaskbarAutoHide => {
                let mut d = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: taskbar(), uCallbackMessage: 0, uEdge: 0, rc: RECT::default(), lParam: LPARAM(0) };
                let state = SHAppBarMessage(ABM_GETSTATE, &mut d);
                dw((state & 1 != 0) as u32)
            }
            Api::LockScreenImage => lock_get()?,
            Api::AutoThemeTask => task_get()?,
        })
    }
}

pub fn api_set(api: Api, v: &Snap) -> Res<()> {
    unsafe {
        match api {
            Api::FontSmoothing => set_ui(SPI_SETFONTSMOOTHING, num(v)?),
            Api::FontSmoothingType => set_pv(SPI_SETFONTSMOOTHINGTYPE, num(v)?),
            Api::ClientAreaAnimation => set_pv(SPI_SETCLIENTAREAANIMATION, num(v)?),
            Api::DragFullWindows => set_ui(SPI_SETDRAGFULLWINDOWS, num(v)?),
            Api::MenuAnimation => set_pv(SPI_SETMENUANIMATION, num(v)?),
            Api::DropShadow => set_pv(SPI_SETDROPSHADOW, num(v)?),
            Api::CursorShadow => set_pv(SPI_SETCURSORSHADOW, num(v)?),
            Api::MouseSpeed => set_pv(SPI_SETMOUSESPEED, num(v)?.clamp(1, 20)),
            Api::MouseTrails => set_ui(SPI_SETMOUSETRAILS, num(v)?),
            Api::SnapToDefault => set_ui(SPI_SETSNAPTODEFBUTTON, num(v)?),
            Api::WheelLines => set_ui(SPI_SETWHEELSCROLLLINES, num(v)?),
            Api::MouseSonar => set_pv(SPI_SETMOUSESONAR, num(v)?),
            Api::MinMaxAnimation => {
                let mut ai = ANIMATIONINFO { cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32, iMinAnimate: num(v)? as i32 };
                SystemParametersInfoW(SPI_SETANIMATION, ai.cbSize, Some(&mut ai as *mut _ as *mut _), flags()).map_err(|e| e.to_string())
            }
            Api::MouseAccel => {
                let mut m: [i32; 3] = if num(v)? != 0 { [6, 10, 1] } else { [0, 0, 0] };
                SystemParametersInfoW(SPI_SETMOUSE, 0, Some(m.as_mut_ptr() as *mut _), flags()).map_err(|e| e.to_string())
            }
            Api::Wallpaper => {
                let path = v.as_ref().and_then(|v| v.as_str()).unwrap_or("");
                let mut w = wide(path);
                SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(w.as_mut_ptr() as *mut _), flags()).map_err(|e| e.to_string())
            }
            Api::TaskbarAutoHide => {
                let on = num(v)? != 0;
                let mut d = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: taskbar(), uCallbackMessage: 0, uEdge: 0, rc: RECT::default(), lParam: LPARAM(0) };
                let state = SHAppBarMessage(ABM_GETSTATE, &mut d) as isize;
                d.lParam = LPARAM(if on { state | 1 } else { state & !1 });
                SHAppBarMessage(ABM_SETSTATE, &mut d);
                Ok(())
            }
            Api::LockScreenImage => lock_set(v),
            Api::AutoThemeTask => task_set(v),
        }
    }
}

/// Sends WM_SETTINGCHANGE with an area name to every top-level window.
fn broadcast(area: &str) {
    let w = wide(area);
    unsafe {
        let mut result = 0usize;
        let _ = SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w.as_ptr() as isize), SMTO_ABORTIFHUNG, 1000, Some(&mut result));
    }
}

pub fn refresh(what: Refresh) -> Res<()> {
    match what {
        Refresh::Theme => broadcast("ImmersiveColorSet"),
        Refresh::Tray => broadcast("TraySettings"),
        Refresh::Policy => broadcast("Policy"),
        Refresh::Shell => unsafe {
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            broadcast("ShellState");
        },
        Refresh::Cursors => unsafe {
            SystemParametersInfoW(SPI_SETCURSORS, 0, None, flags()).map_err(|e| e.to_string())?;
            // The pointer size is taken over by a call of its own, the one the
            // Settings app makes (it has no public name). Without it the size
            // changes at the next sign-in, so a failure is not an error.
            const SPI_SETCURSORSIZE: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0x2029);
            let base = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
                .open_subkey(crate::catalog::CURSORS)
                .and_then(|k| k.get_value::<u32, _>("CursorBaseSize"))
                .unwrap_or(32)
                .clamp(32, 256);
            let _ = SystemParametersInfoW(SPI_SETCURSORSIZE, 0, Some(base as usize as *mut _), flags());
        },
        Refresh::Wallpaper => {
            let cur = api_get(Api::Wallpaper)?;
            api_set(Api::Wallpaper, &cur)?;
        }
        Refresh::Explorer | Refresh::SignOut => {}
    }
    Ok(())
}

// ---------------------------------------------------------------- lock screen

/// file:///C:/A%20B/c.jpg -> C:\A B\c.jpg
pub fn path_from_file_uri(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file:///")?;
    let bytes = rest.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            // `get`: what follows may be the middle of a longer character.
            if let Some(b) = rest.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    Some(String::from_utf8_lossy(&out).replace('/', "\\"))
}

fn lock_get() -> Res<Snap> {
    std::thread::spawn(|| -> Res<Snap> {
        let uri = windows::System::UserProfile::LockScreen::OriginalImageFile().map_err(|e| format!("the lock screen picture could not be read: {e}"))?;
        let s = uri.AbsoluteUri().map_err(|e| e.to_string())?.to_string();
        Ok(Some(RegValue::String(path_from_file_uri(&s).unwrap_or(s))))
    })
    .join()
    .map_err(|_| "the lock screen picture could not be read".to_string())?
}

fn lock_set(v: &Snap) -> Res<()> {
    let path = v.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
    if path.is_empty() || !std::path::Path::new(&path).is_file() {
        return Err("the picture file is not there any more, so the lock screen picture cannot be set to it".into());
    }
    std::thread::spawn(move || -> Res<()> {
        let file = windows::Storage::StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_str())).and_then(|op| op.get()).map_err(|e| format!("the picture could not be opened: {e}"))?;
        use windows::core::Interface;
        let file: windows::Storage::IStorageFile = file.cast().map_err(|e| e.to_string())?;
        windows::System::UserProfile::LockScreen::SetImageFileAsync(&file).and_then(|op| op.get()).map_err(|e| format!("Windows did not accept the lock screen picture: {e}"))
    })
    .join()
    .map_err(|_| "the lock screen picture could not be set".to_string())?
}

// ---------------------------------------------------------------- schedule task

fn decode(bytes: &[u8]) -> String {
    let zeros = bytes.iter().filter(|b| **b == 0).count();
    if bytes.len() >= 2 && zeros > bytes.len() / 4 {
        let w: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        String::from_utf16_lossy(&w)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn task_get() -> Res<Snap> {
    let out = Command::new("schtasks.exe").args(["/query", "/tn", crate::schedule::TASK_NAME, "/xml", "ONE"]).creation_flags(NO_WINDOW).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Ok(None);
    }
    let xml = decode(&out.stdout);
    Ok(crate::schedule::times_from_xml(&xml).map(|(l, d)| RegValue::String(crate::schedule::key(l, d))))
}

fn task_set(v: &Snap) -> Res<()> {
    match v.as_ref().and_then(|v| v.as_str()) {
        None => {
            let out = Command::new("schtasks.exe").args(["/delete", "/tn", crate::schedule::TASK_NAME, "/f"]).creation_flags(NO_WINDOW).output().map_err(|e| e.to_string())?;
            if out.status.success() || task_get()?.is_none() {
                Ok(())
            } else {
                Err(format!("Task Scheduler refused to delete the task: {}", decode(&out.stderr).trim()))
            }
        }
        Some(key) => {
            let (l, d) = crate::schedule::parse(key).ok_or("bad schedule")?;
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let user = format!("{}\\{}", std::env::var("USERDOMAIN").unwrap_or_default(), std::env::var("USERNAME").unwrap_or_default());
            let xml = crate::schedule::task_xml(&exe.to_string_lossy(), &user, l, d);
            let dir = crate::paths::data_dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let file = dir.join("schedule-task.xml");
            let mut bytes = vec![0xff, 0xfe];
            bytes.extend(xml.encode_utf16().flat_map(|u| u.to_le_bytes()));
            std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
            let out = Command::new("schtasks.exe").args(["/create", "/tn", crate::schedule::TASK_NAME, "/xml"]).arg(&file).arg("/f").creation_flags(NO_WINDOW).output().map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&file);
            if out.status.success() {
                Ok(())
            } else {
                Err(format!("Task Scheduler refused the task: {}", decode(&out.stderr).trim()))
            }
        }
    }
}

// ---------------------------------------------------------------- the rest

pub fn windows_build() -> u32 {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
    winreg::RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", KEY_READ)
        .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"))
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

/// True on a PC in the Windows Insider Program (read only: the channel Windows
/// Update records for Insider builds).
pub fn is_insider() -> bool {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
    winreg::RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"SOFTWARE\Microsoft\WindowsSelfHost\Applicability", KEY_READ)
        .and_then(|k| k.get_value::<String, _>("BranchName"))
        .is_ok_and(|b| !b.trim().is_empty())
}

pub fn is_admin() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

pub fn high_contrast() -> bool {
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe {
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() && (hc.dwFlags.0 & HCF_HIGHCONTRASTON.0) != 0
    }
}

/// Minutes after local midnight.
pub fn local_minutes() -> u32 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    t.wHour as u32 * 60 + t.wMinute as u32
}

/// Unix seconds -> "2026-12-21 14:05" in local time.
pub fn local_time_text(unix: i64) -> String {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let ft100 = (unix as u64 + 11_644_473_600) * 10_000_000;
    let ft = FILETIME { dwLowDateTime: ft100 as u32, dwHighDateTime: (ft100 >> 32) as u32 };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc).is_err() || SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_err() {
            return String::new();
        }
    }
    format!("{:04}-{:02}-{:02} {:02}:{:02}", local.wYear, local.wMonth, local.wDay, local.wHour, local.wMinute)
}

/// Restarts Explorer: ends it, and starts it when Windows does not do so
/// itself. Open File Explorer windows close.
pub fn restart_explorer() -> Res<()> {
    let mut session = 0u32;
    // SAFETY: writes into a local.
    let known = unsafe { ProcessIdToSessionId(std::process::id(), &mut session) }.is_ok();
    let mut kill = Command::new("taskkill.exe");
    kill.args(["/f", "/im", "explorer.exe"]);
    if known {
        // Not the Explorer of other people signed in to this PC.
        kill.args(["/fi", &format!("SESSION eq {session}")]);
    }
    let _ = kill.creation_flags(NO_WINDOW).status();
    // Windows starts the taskbar again on its own. Starting a second
    // Explorer meanwhile would only open a File Explorer window.
    std::thread::sleep(std::time::Duration::from_millis(500));
    for _ in 0..20 {
        if !taskbar().0.is_null() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    Command::new(format!(r"{windir}\explorer.exe")).spawn().map(|_| ()).map_err(|e| format!("Explorer could not be started again: {e}. Press Ctrl+Shift+Esc, then File › Run new task › explorer."))
}

/// Asks Windows to refresh its icon cache (`ie4uinit.exe -show`).
pub fn rebuild_icon_cache() -> Res<()> {
    let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let st = Command::new(format!(r"{windir}\System32\ie4uinit.exe")).arg("-show").creation_flags(NO_WINDOW).status().map_err(|e| e.to_string())?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    if st.success() {
        Ok(())
    } else {
        Err("ie4uinit.exe reported an error".into())
    }
}

/// Starts TintForge again with administrator rights (Windows asks first).
pub fn relaunch_as_admin() -> Res<()> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = HSTRING::from(exe.as_os_str());
    let r = unsafe { ShellExecuteW(HWND::default(), windows::core::w!("runas"), &file, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as isize > 32 {
        Ok(())
    } else {
        Err("Windows did not start TintForge as administrator".into())
    }
}

/// Opens a folder or web page with its normal program.
pub fn open(target: &str) {
    let t = HSTRING::from(target);
    unsafe {
        let _ = ShellExecuteW(HWND::default(), windows::core::w!("open"), &t, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn file_uris() {
        assert_eq!(super::path_from_file_uri("file:///C:/Pics/A%20B.jpg").as_deref(), Some(r"C:\Pics\A B.jpg"));
        assert_eq!(super::path_from_file_uri("file:///C:/100%س/a%2").as_deref(), Some(r"C:\100%س\a%2"));
        assert_eq!(super::path_from_file_uri("ms-appdata:///x"), None);
    }
}
