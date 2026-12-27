use std::env;
use std::path::PathBuf;

/// Returns candidate user home directories (primary Windows/Unix home first,
/// followed by optional `AIBAR_EXTRA_HOMES` and opt-in WSL distro homes on Windows).
pub fn candidate_homes() -> Vec<PathBuf> {
    let mut homes = Vec::new();
    for var in ["USERPROFILE", "HOME"] {
        if let Ok(val) = env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                let p = PathBuf::from(trimmed);
                if !homes.contains(&p) {
                    homes.push(p);
                }
            }
        }
    }

    if let Ok(extra) = env::var("AIBAR_EXTRA_HOMES") {
        let sep = if cfg!(windows) { ';' } else { ':' };
        for entry in extra.split(sep) {
            let t = entry.trim();
            if !t.is_empty() {
                let p = PathBuf::from(t);
                if !homes.contains(&p) {
                    homes.push(p);
                }
            }
        }
    }

    // Opt-in WSL fallback discovery without spawning `wsl.exe`.
    // Only probes \\wsl.localhost when explicitly enabled to avoid blocking cold UNC mounts.
    #[cfg(windows)]
    if env::var("AIBAR_ENABLE_WSL_SCAN").as_deref() == Ok("1") {
        for distro in wsl_registered_distros() {
            let home_root = PathBuf::from(format!(r"\\wsl.localhost\{distro}\home"));
            if let Ok(entries) = std::fs::read_dir(&home_root) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && !homes.contains(&p) {
                        homes.push(p);
                    }
                }
            }
        }
    }

    homes
}

#[cfg(windows)]
fn wsl_registered_distros() -> Vec<String> {
    use std::ptr;
    use windows_sys::Win32::System::Registry::*;

    let mut out = Vec::new();
    let subkey: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Lxss"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey = ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) } != 0 {
        return out;
    }

    let mut idx: u32 = 0;
    loop {
        let mut name_buf = [0u16; 256];
        let mut name_len: u32 = name_buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                hkey,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        idx += 1;
        let guid = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        let child_path: Vec<u16> = format!(r"Software\Microsoft\Windows\CurrentVersion\Lxss\{guid}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut child_key = ptr::null_mut();
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, child_path.as_ptr(), 0, KEY_READ, &mut child_key) } == 0 {
            let val_name: Vec<u16> = "DistributionName"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut data = [0u16; 256];
            let mut data_bytes = (data.len() * 2) as u32;
            let mut ty: u32 = 0;
            let q = unsafe {
                RegQueryValueExW(
                    child_key,
                    val_name.as_ptr(),
                    ptr::null(),
                    &mut ty,
                    data.as_mut_ptr() as *mut u8,
                    &mut data_bytes,
                )
            };
            unsafe { RegCloseKey(child_key) };
            if q == 0 && (ty == REG_SZ || ty == REG_EXPAND_SZ) {
                let len = (data_bytes as usize / 2).min(data.len());
                let name = String::from_utf16_lossy(&data[..len])
                    .trim_end_matches('\0')
                    .to_string();
                if !name.is_empty() && !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    unsafe { RegCloseKey(hkey) };
    out
}

pub fn candidate_vscdb_paths(homes: &[PathBuf]) -> Vec<PathBuf> {
    let mut dbs = Vec::new();
    if let Ok(custom) = env::var("ANTIGRAVITY_STATE_DB") {
        let t = custom.trim();
        if !t.is_empty() {
            dbs.push(PathBuf::from(t));
            return dbs;
        }
    }

    if let Ok(appdata) = env::var("APPDATA") {
        let trimmed = appdata.trim();
        if !trimmed.is_empty() {
            let base = PathBuf::from(trimmed);
            dbs.push(base.join("Antigravity").join("User").join("globalStorage").join("state.vscdb"));
            dbs.push(base.join("Antigravity IDE").join("User").join("globalStorage").join("state.vscdb"));
        }
    }

    for home in homes {
        dbs.push(
            home.join("AppData")
                .join("Roaming")
                .join("Antigravity")
                .join("User")
                .join("globalStorage")
                .join("state.vscdb"),
        );
        dbs.push(
            home.join("AppData")
                .join("Roaming")
                .join("Antigravity IDE")
                .join("User")
                .join("globalStorage")
                .join("state.vscdb"),
        );
        dbs.push(
            home.join("Library")
                .join("Application Support")
                .join("Antigravity")
                .join("User")
                .join("globalStorage")
                .join("state.vscdb"),
        );
        dbs.push(
            home.join("Library")
                .join("Application Support")
                .join("Antigravity IDE")
                .join("User")
                .join("globalStorage")
                .join("state.vscdb"),
        );
    }

    dbs
}
