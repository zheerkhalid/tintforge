//! Build script: renders the TintForge icon (vector, via tiny-skia) into a
//! multi-size .ico and a PNG for the window, then embeds the icon, manifest and version info.

#![allow(clippy::field_reassign_with_default)]

use std::{env, fs, path::PathBuf};
use tiny_skia::*;

fn rounded_rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Path {
    let mut pb = PathBuilder::new();
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    pb.quad_to(x1, y0, x1, y0 + r);
    pb.line_to(x1, y1 - r);
    pb.quad_to(x1, y1, x1 - r, y1);
    pb.line_to(x0 + r, y1);
    pb.quad_to(x0, y1, x0, y1 - r);
    pb.line_to(x0, y0 + r);
    pb.quad_to(x0, y0, x0 + r, y0);
    pb.close();
    pb.finish().expect("rounded rect")
}

fn render_icon(size: u32) -> Vec<u8> {
    let mut pm = Pixmap::new(size, size).expect("pixmap");
    let s = size as f32 / 256.0;
    let id = Transform::identity();

    // Background: rounded square, teal -> violet gradient.
    let (x0, y0, x1, y1) = (8.0 * s, 8.0 * s, 248.0 * s, 248.0 * s);
    let bg = rounded_rect(x0, y0, x1, y1, 56.0 * s);
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.shader = LinearGradient::new(
        Point::from_xy(x0, y0),
        Point::from_xy(x1, y1),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0x2d, 0xd4, 0xbf, 255)),
            GradientStop::new(1.0, Color::from_rgba8(0x5b, 0x21, 0xb6, 255)),
        ],
        SpreadMode::Pad,
        id,
    )
    .expect("gradient");
    pm.fill_path(&bg, &paint, FillRule::Winding, id, None);

    let fill = |pm: &mut Pixmap, path: &Path, r: u8, g: u8, b: u8, a: u8| {
        let mut p = Paint::default();
        p.anti_alias = true;
        p.set_color_rgba8(r, g, b, a);
        pm.fill_path(path, &p, FillRule::Winding, id, None);
    };

    // A window: white body, tinted title bar.
    let win = rounded_rect(36.0 * s, 52.0 * s, 196.0 * s, 182.0 * s, 16.0 * s);
    fill(&mut pm, &win, 0xff, 0xff, 0xff, 245);
    let bar = rounded_rect(36.0 * s, 52.0 * s, 196.0 * s, 84.0 * s, 16.0 * s);
    fill(&mut pm, &bar, 0x1e, 0x1b, 0x4b, 255);
    let bar_fix = rounded_rect(36.0 * s, 70.0 * s, 196.0 * s, 86.0 * s, 0.0);
    fill(&mut pm, &bar_fix, 0x1e, 0x1b, 0x4b, 255);
    if size >= 32 {
        // Three colour swatches inside the window.
        for (i, c) in [(0x2d, 0xd4, 0xbf), (0x8b, 0x5c, 0xf6), (0xf4, 0x72, 0xb6)].iter().enumerate() {
            let x = 54.0 + 40.0 * i as f32;
            let sw = rounded_rect(x * s, 102.0 * s, (x + 30.0) * s, 132.0 * s, 7.0 * s);
            fill(&mut pm, &sw, c.0, c.1, c.2, 255);
        }
    }

    // A tint drop over the bottom-right corner.
    let mut pb = PathBuilder::new();
    let (cx, cy, r) = (180.0 * s, 180.0 * s, 44.0 * s);
    pb.move_to(cx, cy - r * 1.75);
    pb.cubic_to(cx + r * 0.35, cy - r * 1.1, cx + r, cy - r * 0.55, cx + r, cy);
    pb.cubic_to(cx + r, cy + r * 0.56, cx + r * 0.56, cy + r, cx, cy + r);
    pb.cubic_to(cx - r * 0.56, cy + r, cx - r, cy + r * 0.56, cx - r, cy);
    pb.cubic_to(cx - r, cy - r * 0.55, cx - r * 0.35, cy - r * 1.1, cx, cy - r * 1.75);
    pb.close();
    let drop = pb.finish().expect("drop");
    let mut stroke = Stroke::default();
    stroke.width = 10.0 * s;
    let mut p = Paint::default();
    p.anti_alias = true;
    p.set_color_rgba8(0xff, 0xff, 0xff, 255);
    pm.stroke_path(&drop, &p, &stroke, id, None);
    let mut dp = Paint::default();
    dp.anti_alias = true;
    dp.shader = LinearGradient::new(
        Point::from_xy(cx, cy - r * 1.75),
        Point::from_xy(cx, cy + r),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0xfb, 0xbf, 0x24, 255)),
            GradientStop::new(1.0, Color::from_rgba8(0xf4, 0x3f, 0x5e, 255)),
        ],
        SpreadMode::Pad,
        id,
    )
    .expect("drop gradient");
    pm.fill_path(&drop, &dp, FillRule::Winding, id, None);

    pm.encode_png().expect("png")
}

fn write_ico(path: &PathBuf, sizes: &[u32]) {
    let pngs: Vec<Vec<u8>> = sizes.iter().map(|&s| render_icon(s)).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (i, &s) in sizes.iter().enumerate() {
        let b = if s >= 256 { 0 } else { s as u8 };
        out.extend_from_slice(&[b, b, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&(pngs[i].len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += pngs[i].len() as u32;
    }
    for p in &pngs {
        out.extend_from_slice(p);
    }
    fs::write(path, out).expect("write ico");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let ico = out.join("tintforge.ico");
    write_ico(&ico, &[16, 20, 24, 32, 40, 48, 64, 256]);
    let png = render_icon(256);
    fs::write(out.join("icon-256.png"), &png).expect("write png");
    // Everything above goes to OUT_DIR only. The committed docs/assets/tintforge-icon.png
    // is refreshed only on request: FORGE_WRITE_DOCS_ICON=1 cargo build
    println!("cargo:rerun-if-env-changed=FORGE_WRITE_DOCS_ICON");
    if env::var_os("FORGE_WRITE_DOCS_ICON").is_some() {
        let docs_png = PathBuf::from("docs/assets/tintforge-icon.png");
        if fs::read(&docs_png).ok().as_deref() != Some(&png[..]) {
            let _ = fs::create_dir_all("docs/assets");
            let _ = fs::write(&docs_png, &png);
        }
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ver = env::var("CARGO_PKG_VERSION").expect("version");
    let parts: Vec<u16> = ver
        .split(['.', '-'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect();
    let (ma, mi, pa) = (
        parts[0],
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    );
    let ver4 = format!("{ma}.{mi}.{pa}.0");
    println!("cargo:rerun-if-changed=res/tintforge.manifest.in");
    let manifest = fs::read_to_string("res/tintforge.manifest.in")
        .expect("manifest")
        .replace("@VERSION4@", &ver4);
    let manifest_path = out.join("tintforge.manifest");
    fs::write(&manifest_path, manifest).expect("write manifest");
    let esc = |p: &PathBuf| p.display().to_string().replace('\\', "\\\\");
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{ico}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {ma},{mi},{pa},0
PRODUCTVERSION {ma},{mi},{pa},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Zheer Khalid (zheer.dev)"
      VALUE "FileDescription", "TintForge Windows appearance customizer"
      VALUE "FileVersion", "{ver}"
      VALUE "InternalName", "TintForge"
      VALUE "LegalCopyright", "Copyright (c) 2026 Zheer Khalid. MIT License."
      VALUE "OriginalFilename", "TintForge.exe"
      VALUE "ProductName", "TintForge"
      VALUE "ProductVersion", "{ver}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        ico = esc(&ico),
        manifest = esc(&manifest_path),
    );
    let rc_path = out.join("tintforge.rc");
    fs::write(&rc_path, rc).expect("write rc");
    embed_resource::compile(&rc_path, embed_resource::NONE);
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
}
