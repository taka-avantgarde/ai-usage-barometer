use std::env;
use std::fs;
use std::path::PathBuf;

const BG: (u8, u8, u8) = (0x20, 0x25, 0x2B);
const BAR_BG: (u8, u8, u8) = (0x33, 0x3A, 0x42);
const BARS: [((u8, u8, u8), f32); 3] = [
    ((0xC6, 0x6D, 0x28), 0.88), // Claude
    ((0x1A, 0x8B, 0xA6), 0.43), // Codex
    ((0x15, 0x8F, 0x6A), 0.99), // Gemini
];

/// Generate an uncompressed 32-bit BGRA ICO containing multiple sizes.
fn build_ico(sizes: &[u32]) -> Vec<u8> {
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &size in sizes {
        frames.push((size, build_dib_frame(size)));
    }

    let mut out = Vec::new();
    // ICONDIR header
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (frames.len() as u32) * 16u32;
    for (size, frame) in &frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += frame.len() as u32;
    }

    for (_, frame) in frames {
        out.extend_from_slice(&frame);
    }
    out
}

fn build_dib_frame(n: u32) -> Vec<u8> {
    let n_f = n as f32;
    let r = n_f * 0.22;
    let pad = n_f * 0.14;
    let bar_h = n_f * 0.11;
    let gap = (n_f - pad * 2.0 - bar_h * 3.0) / 2.0;
    let span = n_f - pad * 2.0;

    let mask_row_bytes = n.div_ceil(32) * 4;
    let pixel_bytes = n * n * 4;
    let mask_bytes = mask_row_bytes * n;

    let mut buf = Vec::with_capacity(40 + (pixel_bytes + mask_bytes) as usize);
    // BITMAPINFOHEADER (40 bytes)
    buf.extend_from_slice(&40u32.to_le_bytes());
    buf.extend_from_slice(&(n as i32).to_le_bytes());
    buf.extend_from_slice(&((n * 2) as i32).to_le_bytes()); // XOR + AND height
    buf.extend_from_slice(&1u16.to_le_bytes()); // planes
    buf.extend_from_slice(&32u16.to_le_bytes()); // bit count
    buf.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    buf.extend_from_slice(&(pixel_bytes + mask_bytes).to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGRA pixels
    for row_from_bottom in 0..n {
        let y = (n - 1 - row_from_bottom) as f32;
        for x_i in 0..n {
            let x = x_i as f32;
            let cx = (x + 0.5).clamp(r, n_f - r);
            let cy = (y + 0.5).clamp(r, n_f - r);
            let dx = x + 0.5 - cx;
            let dy = y + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let edge = r - dist + 0.5;
            if edge <= 0.0 {
                buf.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let alpha = (edge.clamp(0.0, 1.0) * 255.0).round() as u8;
            let mut rgb = BG;
            for (i, (colour, left)) in BARS.iter().enumerate() {
                let top = pad + (i as f32) * (bar_h + gap);
                if y >= top && y < top + bar_h && x >= pad && x < n_f - pad {
                    rgb = if x < pad + span * left {
                        *colour
                    } else {
                        BAR_BG
                    };
                    break;
                }
            }
            buf.extend_from_slice(&[rgb.2, rgb.1, rgb.0, alpha]);
        }
    }

    // AND mask (all zero since 32-bit alpha channel is authoritative)
    buf.resize(buf.len() + mask_bytes as usize, 0);
    buf
}

fn parse_version_tuple(version: &str) -> (u16, u16, u16, u16) {
    let mut parts = version
        .trim_start_matches('v')
        .split('.')
        .filter_map(|p| p.parse::<u16>().ok());
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.11.0".to_string());
    let (maj, min, pat, bld) = parse_version_tuple(&version);

    let ico_path = out_dir.join("app.ico");
    let ico_bytes = build_ico(&[16, 24, 32, 48, 64, 256]);
    fs::write(&ico_path, ico_bytes).expect("failed to write app.ico");

    let manifest_path = out_dir.join("app.manifest");
    let manifest = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{maj}.{min}.{pat}.{bld}" processorArchitecture="*" name="AtlasAssociates.AIUsageBarometer" type="win32"/>
  <description>AI Usage Barometer</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
      <supportedOS Id="{{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}}"/>
      <supportedOS Id="{{1f676c76-80e1-4239-95bb-83d0f6d0da78}}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#
    );
    fs::write(&manifest_path, manifest).expect("failed to write app.manifest");

    let rc_path = out_dir.join("app.rc");
    let rc = format!(
        r#"1 ICON "app.ico"
1 24 "app.manifest"
1 VERSIONINFO
FILEVERSION {maj},{min},{pat},{bld}
PRODUCTVERSION {maj},{min},{pat},{bld}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Atlas Associates Inc."
      VALUE "FileDescription", "AI Usage Barometer"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "AIUsageBarometer"
      VALUE "LegalCopyright", "Copyright (c) 2026 Takayuki Miyano / Atlas Associates Inc."
      VALUE "OriginalFilename", "AIUsageBarometer.exe"
      VALUE "ProductName", "AI Usage Barometer"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    fs::write(&rc_path, rc).expect("failed to write app.rc");

    let _ = embed_resource::compile(&rc_path, embed_resource::NONE);
}
