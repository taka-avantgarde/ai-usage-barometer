use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::model::UpdateInfo;
use crate::palette::{is_valid_semver, semver_is_newer, APP_VERSION};
use crate::providers::http::HttpClient;
use crate::settings::{write_atomic, SettingsStore};

/// Returns the MSIX Package Family Name when running inside a packaged
/// Microsoft Store container, or `None` for unpackaged Win32 / portable runs.
/// Uses dynamic `GetProcAddress` lookup on `kernel32.dll` so zero new static
/// DLL imports enter the PE import table.
#[cfg(windows)]
pub fn msix_package_family_name() -> Option<String> {
    use std::ptr;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

    type GetCurrentPfnFn = unsafe extern "system" fn(*mut u32, *mut u16) -> i32;
    const ERROR_INSUFFICIENT_BUFFER: i32 = 122;

    static CACHED: OnceLock<Option<String>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            let k32: Vec<u16> = "kernel32.dll\0".encode_utf16().collect();
            let hmod = unsafe { GetModuleHandleW(k32.as_ptr()) };
            if hmod.is_null() {
                return None;
            }
            let proc = unsafe { GetProcAddress(hmod, b"GetCurrentPackageFamilyName\0".as_ptr()) }?;
            let get_pfn: GetCurrentPfnFn = unsafe { core::mem::transmute(proc) };

            let mut len: u32 = 0;
            let rc = unsafe { get_pfn(&mut len, ptr::null_mut()) };
            if rc != ERROR_INSUFFICIENT_BUFFER || len == 0 || len > 256 {
                return None;
            }
            let mut buf = vec![0u16; len as usize];
            let rc2 = unsafe { get_pfn(&mut len, buf.as_mut_ptr()) };
            if rc2 != 0 || len == 0 {
                return None;
            }
            let end = (len as usize).saturating_sub(1).min(buf.len());
            let pfn = String::from_utf16_lossy(&buf[..end]).trim().to_string();
            if pfn.is_empty() {
                None
            } else {
                Some(pfn)
            }
        })
        .clone()
}

#[cfg(not(windows))]
pub fn msix_package_family_name() -> Option<String> {
    std::env::var("AIBAR_TEST_MSIX_PFN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn is_msix_packaged() -> bool {
    msix_package_family_name().is_some()
}

const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/taka-avantgarde/ai-usage-barometer/releases/latest";
const ALLOWED_DOWNLOAD_PREFIX: &str =
    "https://github.com/taka-avantgarde/ai-usage-barometer/releases/download/";

fn file_mtime_secs(path: &std::path::Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn check_latest_release(
    store: &SettingsStore,
    client: &dyn HttpClient,
    force: bool,
    now: i64,
) -> UpdateInfo {
    if is_msix_packaged() {
        return UpdateInfo {
            available: false,
            latest: String::new(),
        };
    }
    let file = store.file_path("latest_release");
    let ttl = if force { 30 } else { 900 };
    let mut latest = String::new();

    if file.is_file() && now - file_mtime_secs(&file) < ttl {
        if let Ok(raw) = fs::read_to_string(&file) {
            let trimmed = raw.trim();
            if is_valid_semver(trimmed) {
                latest = trimmed.to_string();
            }
        }
    }

    if latest.is_empty() {
        let headers = [
            ("Accept", "application/vnd.github+json"),
            ("User-Agent", "AIUsageBarometer"),
        ];
        if let Ok(resp) = client.request("GET", RELEASES_LATEST_URL, &headers, None, 6000, false) {
            if resp.status == 200 {
                if let Ok(v) = serde_json::from_slice::<Value>(&resp.body) {
                    if let Some(tag) = v.get("tag_name").and_then(Value::as_str) {
                        if is_valid_semver(tag) {
                            latest = tag.to_string();
                            let _ = write_atomic(&file, format!("{latest}\n").as_bytes());
                        }
                    }
                }
            }
        }
    }

    let available = !latest.is_empty() && semver_is_newer(&latest, APP_VERSION);
    UpdateInfo { available, latest }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn expected_sha256_from_sums(sums_text: &str, filename: &str) -> Option<String> {
    let target = filename.to_ascii_lowercase();
    for line in sums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*').to_ascii_lowercase();
        if name == target && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn download_and_verify_installer(
    store: &SettingsStore,
    client: &dyn HttpClient,
) -> Result<(String, PathBuf), String> {
    if is_msix_packaged() {
        return Err("updates are managed by Microsoft Store".to_string());
    }
    let headers = [
        ("Accept", "application/vnd.github+json"),
        ("User-Agent", "AIUsageBarometer"),
    ];
    let resp = client.request("GET", RELEASES_LATEST_URL, &headers, None, 10_000, false)?;
    if resp.status != 200 {
        return Err(format!("GitHub API returned HTTP {}", resp.status));
    }
    let release: Value =
        serde_json::from_slice(&resp.body).map_err(|_| "invalid release JSON".to_string())?;
    let tag = release
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if !is_valid_semver(&tag) {
        return Err("invalid release SemVer tag".to_string());
    }
    if !semver_is_newer(&tag, APP_VERSION) {
        return Err("already up to date".to_string());
    }
    let ver_clean = tag.strip_prefix('v').unwrap_or(&tag);
    let expected_exe_name = format!("AIUsageBarometer-Setup-v{ver_clean}.exe");
    let expected_sums_name = format!("SHA256SUMS-Windows-v{ver_clean}.txt");

    let assets = release
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| "release has no assets".to_string())?;

    let mut exe_url: Option<String> = None;
    let mut sums_url: Option<String> = None;
    for a in assets {
        let name = a.get("name").and_then(Value::as_str).unwrap_or("");
        let url = a
            .get("browser_download_url")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !url.starts_with(ALLOWED_DOWNLOAD_PREFIX) {
            continue;
        }
        if name == expected_exe_name {
            exe_url = Some(url.to_string());
        } else if name == expected_sums_name || name == "SHA256SUMS.txt" {
            sums_url = Some(url.to_string());
        }
    }

    let exe_url = exe_url.ok_or_else(|| "Windows installer asset not found".to_string())?;
    let exe_resp = client.request("GET", &exe_url, &[("User-Agent", "AIUsageBarometer")], None, 60_000, false)?;
    if exe_resp.status != 200 {
        return Err(format!("installer download failed (HTTP {})", exe_resp.status));
    }
    if exe_resp.body.len() <= 65_536 || !exe_resp.body.starts_with(b"MZ") {
        return Err("downloaded installer is not a valid PE executable".to_string());
    }

    if let Some(s_url) = sums_url {
        let s_resp = client.request("GET", &s_url, &[("User-Agent", "AIUsageBarometer")], None, 15_000, false)?;
        if s_resp.status != 200 {
            return Err("SHA256SUMS download failed".to_string());
        }
        let s_text = String::from_utf8_lossy(&s_resp.body);
        let expected = expected_sha256_from_sums(&s_text, &expected_exe_name)
            .ok_or_else(|| "installer entry missing from SHA256SUMS".to_string())?;
        let actual = sha256_hex(&exe_resp.body);
        if actual != expected {
            return Err("SHA-256 verification failed".to_string());
        }
    }

    let updates_dir = store.dir().join("updates");
    fs::create_dir_all(&updates_dir).map_err(|e| e.to_string())?;
    let dest = updates_dir.join(&expected_exe_name);
    write_atomic(&dest, &exe_resp.body).map_err(|e| e.to_string())?;
    store.write("auto_updated_version", &tag);
    Ok((tag, dest))
}

#[cfg(windows)]
pub fn launch_installer_detached(exe_path: &std::path::Path) -> Result<(), String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS, PROCESS_INFORMATION,
        STARTUPINFOW,
    };

    let cmd = format!("\"{}\" /S /AUTORELAUNCH=1", exe_path.display());
    let mut cmd_w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
    let mut si: STARTUPINFOW = unsafe { core::mem::zeroed() };
    si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = unsafe { core::mem::zeroed() };

    let ok = unsafe {
        CreateProcessW(
            ptr::null(),
            cmd_w.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP,
            ptr::null(),
            ptr::null(),
            &si,
            &mut pi,
        )
    };
    if ok == 0 {
        return Err("CreateProcessW failed".to_string());
    }
    unsafe {
        if !pi.hThread.is_null() {
            CloseHandle(pi.hThread);
        }
        if !pi.hProcess.is_null() {
            CloseHandle(pi.hProcess);
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_installer_detached(_exe_path: &std::path::Path) -> Result<(), String> {
    Err("not supported on non-Windows host".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_parser_and_sha256_match() {
        let h = sha256_hex(b"hello world");
        let text = format!("{h}  AIUsageBarometer-Setup-v0.12.0.exe\n");
        assert_eq!(
            expected_sha256_from_sums(&text, "AIUsageBarometer-Setup-v0.12.0.exe"),
            Some(h)
        );
        assert_eq!(expected_sha256_from_sums(&text, "other.exe"), None);
    }

    #[test]
    fn msix_mode_disables_self_update() {
        struct PanicClient;
        impl HttpClient for PanicClient {
            fn request(
                &self,
                _method: &str,
                _url: &str,
                _headers: &[(&str, &str)],
                _body: Option<&[u8]>,
                _timeout_ms: u32,
                _insecure: bool,
            ) -> Result<crate::providers::http::HttpResponse, String> {
                panic!("HTTP client must not be called in MSIX mode");
            }
        }

        let dir = std::env::temp_dir().join(format!("aib-msix-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = SettingsStore::new(dir.clone());
        std::env::set_var(
            "AIBAR_TEST_MSIX_PFN",
            "AtlasAssociatesInc.AIUsageBarometer_n7a86xd6tnzqc",
        );

        let info = check_latest_release(&store, &PanicClient, true, 1_700_000_000);
        assert!(!info.available);
        assert!(info.latest.is_empty());

        let err = download_and_verify_installer(&store, &PanicClient).unwrap_err();
        assert_eq!(err, "updates are managed by Microsoft Store");

        std::env::remove_var("AIBAR_TEST_MSIX_PFN");
        let _ = fs::remove_dir_all(&dir);
    }
}
