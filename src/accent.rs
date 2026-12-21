//! Accent colours: parsing, the shades Windows keeps in `AccentPalette`, and
//! the values written for one colour.

use crate::model::{Hive, RegValue, Target, W};

pub const DESK: &str = r"Control Panel\Desktop";
pub const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
pub const DWM: &str = r"Software\Microsoft\Windows\DWM";

/// The Windows default accent (blue).
pub const DEFAULT: &str = "#0078d4";

/// Colours offered in the picker (a subset of the Windows accent grid).
pub const PRESETS: [(&str, &str); 18] = [
    ("#0078d4", "Blue (Windows default)"),
    ("#0063b1", "Navy"),
    ("#0099bc", "Sea blue"),
    ("#00b7c3", "Seafoam"),
    ("#00b294", "Mint"),
    ("#10893e", "Green"),
    ("#498205", "Moss"),
    ("#ffb900", "Gold"),
    ("#ff8c00", "Orange"),
    ("#da3b01", "Rust"),
    ("#e81123", "Red"),
    ("#ea005e", "Rose"),
    ("#e3008c", "Pink"),
    ("#b146c2", "Orchid"),
    ("#744da9", "Violet"),
    ("#6b69d6", "Iris"),
    ("#68768a", "Steel"),
    ("#7a7574", "Stone"),
];

pub fn parse(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// 0xAABBGGRR, the layout of AccentColorMenu, StartColorMenu and DWM AccentColor.
pub fn abgr(c: [u8; 3]) -> u32 {
    0xff00_0000 | (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32
}

pub fn from_abgr(v: u32) -> [u8; 3] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}

/// 0xAARRGGBB, the layout of DWM ColorizationColor.
pub fn argb(c: [u8; 3], alpha: u8) -> u32 {
    (alpha as u32) << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

fn lighten(c: [u8; 3], t: f32) -> [u8; 3] {
    c.map(|x| (x as f32 + (255.0 - x as f32) * t).round() as u8)
}

fn darken(c: [u8; 3], t: f32) -> [u8; 3] {
    c.map(|x| (x as f32 * (1.0 - t)).round() as u8)
}

/// The eight shades Windows stores in `AccentPalette` (lightest to darkest,
/// then a grey), each as R, G, B, 0.
pub fn shades(c: [u8; 3]) -> [[u8; 3]; 8] {
    [lighten(c, 0.6), lighten(c, 0.4), lighten(c, 0.2), c, darken(c, 0.25), darken(c, 0.45), darken(c, 0.65), [0x88, 0x88, 0x88]]
}

pub fn palette_bytes(c: [u8; 3]) -> Vec<u8> {
    shades(c).iter().flat_map(|s| [s[0], s[1], s[2], 0]).collect()
}

fn w(path: &str, name: &str, v: RegValue) -> W {
    W { target: Target::reg(Hive::CurrentUser, path, name), val: Some(v), implicit: false }
}

/// The values written for an accent choice: "auto" or "#rrggbb".
pub fn writes(key: &str) -> Option<Vec<W>> {
    if key == "auto" {
        return Some(vec![w(DESK, "AutoColorization", RegValue::Dword(1))]);
    }
    let c = parse(key)?;
    let s = shades(c);
    Some(vec![
        w(DESK, "AutoColorization", RegValue::Dword(0)),
        w(ACCENT, "AccentPalette", RegValue::Binary(palette_bytes(c))),
        w(ACCENT, "AccentColorMenu", RegValue::Dword(abgr(c))),
        w(ACCENT, "StartColorMenu", RegValue::Dword(abgr(s[5]))),
        w(DWM, "AccentColor", RegValue::Dword(abgr(c))),
        w(DWM, "ColorizationColor", RegValue::Dword(argb(c, 0xc4))),
        w(DWM, "ColorizationAfterglow", RegValue::Dword(argb(c, 0xc4))),
    ])
}

/// The accent choice key for values read from Windows.
pub fn key_from(auto: Option<u32>, accent_menu: Option<u32>) -> String {
    if auto == Some(1) {
        return "auto".into();
    }
    match accent_menu {
        Some(v) => hex(from_abgr(v)),
        None => DEFAULT.into(),
    }
}

pub fn label(key: &str) -> String {
    if key == "auto" {
        return "Automatic (picked from the wallpaper)".into();
    }
    PRESETS.iter().find(|(h, _)| h.eq_ignore_ascii_case(key)).map(|(h, n)| format!("{n} {h}")).unwrap_or_else(|| format!("Custom {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_layouts() {
        let c = parse("#0078D4").unwrap();
        assert_eq!(c, [0x00, 0x78, 0xd4]);
        assert_eq!(abgr(c), 0xffd47800);
        assert_eq!(from_abgr(abgr(c)), c);
        assert_eq!(argb(c, 0xc4), 0xc40078d4);
        assert_eq!(hex(c), "#0078d4");
        assert!(parse("#12345").is_none() && parse("zzzzzz").is_none());
        let p = palette_bytes(c);
        assert_eq!(p.len(), 32);
        assert_eq!(&p[12..16], &[0x00, 0x78, 0xd4, 0]);
        assert_eq!(key_from(Some(1), Some(0xff0000ff)), "auto");
        assert_eq!(key_from(Some(0), Some(abgr([0xe8, 0x11, 0x23]))), "#e81123");
        assert_eq!(key_from(None, None), DEFAULT);
        assert_eq!(writes("auto").unwrap().len(), 1);
        assert_eq!(writes("#e81123").unwrap().len(), 7);
        assert!(writes("blue").is_none());
    }
}
