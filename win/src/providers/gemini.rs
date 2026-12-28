use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{ServiceUsage, WindowUsage};
use crate::palette::{format_remaining, parse_iso_epoch, used_to_color_hex, ServiceId, GM_OK};
use crate::providers::http::HttpClient;
use crate::settings::{write_atomic, SettingsStore};

const ERR_WAIT: &str = "Waiting for Gemini data (open Antigravity once)";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiWindow {
    label: String,
    used_percent: i32,
    resets_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiCache {
    source: String,
    fetched_at: i64,
    primary: GeminiWindow,
    secondary: GeminiWindow,
}

fn parse_reset_value(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => parse_iso_epoch(s).unwrap_or(0),
        _ => 0,
    }
}

fn parse_quota_summary(qdata: &Value, now: i64) -> Option<GeminiCache> {
    let resp = qdata.get("response").unwrap_or(qdata);
    let groups = resp.get("groups")?.as_array()?;
    let gm_group = groups
        .iter()
        .find(|g| {
            g.get("displayName")
                .and_then(Value::as_str)
                .map(|s| s.to_ascii_lowercase().contains("gemini"))
                .unwrap_or(false)
        })
        .or_else(|| groups.first())?;
    let buckets = gm_group.get("buckets")?.as_array()?;

    let mut w5: Option<GeminiWindow> = None;
    let mut w7: Option<GeminiWindow> = None;

    for b in buckets {
        let bid = b
            .get("bucketId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        let win = b
            .get("window")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut rem = b
            .get("remainingFraction")
            .and_then(Value::as_f64)
            .unwrap_or(1.0);
        let mut rts = parse_reset_value(b.get("resetTime"));
        if rts > 0 && rts <= now {
            rem = 1.0;
            rts = 0;
        }
        let used_percent = ((1.0 - rem) * 100.0).round().clamp(0.0, 100.0) as i32;
        if win.contains("5h") || bid.contains("5h") {
            w5 = Some(GeminiWindow {
                label: "5h".into(),
                used_percent,
                resets_at: rts,
            });
        } else if win.contains("week") || win.contains("7d") || win.contains("1w") || bid.contains("week") || bid.contains("7d") || bid.contains("1w") {
            w7 = Some(GeminiWindow {
                label: "1w".into(),
                used_percent,
                resets_at: rts,
            });
        }
    }

    if w5.is_none() && w7.is_none() {
        return None;
    }

    Some(GeminiCache {
        source: "live".into(),
        fetched_at: now,
        primary: w5.unwrap_or(GeminiWindow {
            label: "5h".into(),
            used_percent: 0,
            resets_at: 0,
        }),
        secondary: w7.unwrap_or(GeminiWindow {
            label: "1w".into(),
            used_percent: 0,
            resets_at: 0,
        }),
    })
}

fn build_from_models(
    source: &str,
    models: &[(String, f64, i64)],
    fallback_secondary: Option<&GeminiWindow>,
    now: i64,
) -> Option<GeminiCache> {
    let mut filtered: Vec<&(String, f64, i64)> = models
        .iter()
        .filter(|(name, _, _)| {
            let l = name.to_ascii_lowercase();
            (l.contains("gemini") || l.contains("orchestrator"))
                && !l.contains("claude")
                && !l.contains("gpt")
        })
        .collect();
    if filtered.is_empty() {
        filtered = models.iter().collect();
    }
    if filtered.is_empty() {
        return None;
    }

    let mut best: Option<(i32, i64)> = None;
    for (_, rem_in, rts_in) in filtered {
        let mut rem = *rem_in;
        let mut rts = *rts_in;
        if rts > 0 && rts <= now {
            rem = 1.0;
            rts = 0;
        }
        let used = ((1.0 - rem) * 100.0).round().clamp(0.0, 100.0) as i32;
        if best.map(|b| (used, rts) > b).unwrap_or(true) {
            best = Some((used, rts));
        }
    }
    let (used_percent, resets_at) = best?;
    let secondary = fallback_secondary
        .cloned()
        .map(|mut w| {
            w.label = "1w".into();
            if w.resets_at > 0 && w.resets_at <= now {
                w.used_percent = 0;
                w.resets_at = 0;
            }
            w
        })
        .unwrap_or(GeminiWindow {
            label: "1w".into(),
            used_percent: 0,
            resets_at: 0,
        });

    Some(GeminiCache {
        source: source.to_string(),
        fetched_at: now,
        primary: GeminiWindow {
            label: "5h".into(),
            used_percent,
            resets_at,
        },
        secondary,
    })
}

fn parse_ustatus_value(
    ustatus: &Value,
    source: &str,
    fallback_secondary: Option<&GeminiWindow>,
    now: i64,
) -> Option<GeminiCache> {
    let configs = ustatus
        .get("cascadeModelConfigData")
        .and_then(|d| d.get("clientModelConfigs"))
        .and_then(Value::as_array)?;
    let mut models = Vec::new();
    for m in configs {
        let name = m
            .get("label")
            .or_else(|| m.get("name"))
            .or_else(|| m.get("modelId"))
            .and_then(Value::as_str)
            .unwrap_or("Gemini")
            .to_string();
        let q = m.get("quotaInfo").unwrap_or(m);
        let rem = q
            .get("remainingFraction")
            .or_else(|| m.get("remainingFraction"))
            .and_then(Value::as_f64)
            .unwrap_or(1.0);
        let rts = parse_reset_value(q.get("resetTime").or_else(|| m.get("resetTime")));
        models.push((name, rem, rts));
    }
    build_from_models(source, &models, fallback_secondary, now)
}

/// Decodes Antigravity `state.vscdb` double-base64 protobuf blob for `antigravityUnifiedStateSync.userStatus`.
pub fn decode_vscdb_user_status_base64(
    val: &str,
    fallback_secondary: Option<&GeminiWindow>,
    now: i64,
) -> Option<GeminiCache> {
    let raw = BASE64.decode(val.trim()).ok()?;
    let mut best_run: Option<&[u8]> = None;
    let mut i = 0;
    while i < raw.len() {
        let is_b64 = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=');
        if is_b64(raw[i]) {
            let start = i;
            while i < raw.len() && is_b64(raw[i]) {
                i += 1;
            }
            if i - start >= 100 && best_run.map(|r| i - start > r.len()).unwrap_or(true) {
                best_run = Some(&raw[start..i]);
            }
        } else {
            i += 1;
        }
    }
    let inner = BASE64.decode(best_run?).ok()?;

    let mut models = Vec::new();
    let mut pos = 0;
    while pos < inner.len() {
        let matched = if inner[pos..].starts_with(b"Gemini ") {
            true
        } else {
            inner[pos..].starts_with(b"Orchestrator ")
        };
        if !matched {
            pos += 1;
            continue;
        }
        let start = pos;
        while pos < inner.len() && inner[pos] >= 0x20 && !inner[pos..].starts_with(b"z\r\r") {
            pos += 1;
        }
        let name = String::from_utf8_lossy(&inner[start..pos]).to_string();
        let chunk_end = (pos + 80).min(inner.len());
        let chunk = &inner[pos..chunk_end];
        if let Some(q_pos) = chunk.windows(3).position(|w| w == b"z\r\r") {
            if q_pos + 7 <= chunk.len() {
                let flt_bytes = [
                    chunk[q_pos + 3],
                    chunk[q_pos + 4],
                    chunk[q_pos + 5],
                    chunk[q_pos + 6],
                ];
                let rem_frac = f32::from_le_bytes(flt_bytes) as f64;
                let mut reset_ts = 0i64;
                let tail = &chunk[q_pos + 7..];
                for t in 0..tail.len().saturating_sub(3) {
                    if tail[t] == 0x12 && (0x01..=0x10).contains(&tail[t + 1]) && tail[t + 2] == 0x08 {
                        let mut ts = 0i64;
                        let mut shift = 0;
                        for &b in &tail[t + 3..] {
                            ts |= ((b & 0x7f) as i64) << shift;
                            shift += 7;
                            if (b & 0x80) == 0 || shift >= 63 {
                                break;
                            }
                        }
                        reset_ts = ts;
                        break;
                    }
                }
                if (0.0..=1.0).contains(&rem_frac) {
                    models.push((name, rem_frac, reset_ts));
                }
            }
        }
    }
    build_from_models("state.vscdb", &models, fallback_secondary, now)
}

#[cfg(windows)]
fn read_vscdb_value(db_path: &Path) -> Option<String> {
    use std::ffi::CString;
    use std::ptr;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };

    type SqliteOpenV2 = unsafe extern "C" fn(
        *const core::ffi::c_char,
        *mut *mut core::ffi::c_void,
        core::ffi::c_int,
        *const core::ffi::c_char,
    ) -> core::ffi::c_int;
    type SqlitePrepareV2 = unsafe extern "C" fn(
        *mut core::ffi::c_void,
        *const core::ffi::c_char,
        core::ffi::c_int,
        *mut *mut core::ffi::c_void,
        *mut *const core::ffi::c_char,
    ) -> core::ffi::c_int;
    type SqliteStep = unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int;
    type SqliteColumnText = unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int) -> *const u8;
    type SqliteColumnBytes = unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int) -> core::ffi::c_int;
    type SqliteFinalize = unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int;
    type SqliteClose = unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int;

    const SQLITE_OK: core::ffi::c_int = 0;
    const SQLITE_ROW: core::ffi::c_int = 100;
    const SQLITE_OPEN_READONLY: core::ffi::c_int = 0x0000_0001;

    let dll_name: Vec<u16> = "winsqlite3.dll\0".encode_utf16().collect();
    let hmod = unsafe { LoadLibraryExW(dll_name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    if hmod.is_null() {
        return None;
    }

    let result = (|| -> Option<String> {
        let open_p = unsafe { GetProcAddress(hmod, b"sqlite3_open_v2\0".as_ptr()) }?;
        let prep_p = unsafe { GetProcAddress(hmod, b"sqlite3_prepare_v2\0".as_ptr()) }?;
        let step_p = unsafe { GetProcAddress(hmod, b"sqlite3_step\0".as_ptr()) }?;
        let text_p = unsafe { GetProcAddress(hmod, b"sqlite3_column_text\0".as_ptr()) }?;
        let bytes_p = unsafe { GetProcAddress(hmod, b"sqlite3_column_bytes\0".as_ptr()) }?;
        let fin_p = unsafe { GetProcAddress(hmod, b"sqlite3_finalize\0".as_ptr()) }?;
        let close_p = unsafe { GetProcAddress(hmod, b"sqlite3_close\0".as_ptr()) }?;

        let sqlite3_open_v2: SqliteOpenV2 = unsafe { core::mem::transmute(open_p) };
        let sqlite3_prepare_v2: SqlitePrepareV2 = unsafe { core::mem::transmute(prep_p) };
        let sqlite3_step: SqliteStep = unsafe { core::mem::transmute(step_p) };
        let sqlite3_column_text: SqliteColumnText = unsafe { core::mem::transmute(text_p) };
        let sqlite3_column_bytes: SqliteColumnBytes = unsafe { core::mem::transmute(bytes_p) };
        let sqlite3_finalize: SqliteFinalize = unsafe { core::mem::transmute(fin_p) };
        let sqlite3_close: SqliteClose = unsafe { core::mem::transmute(close_p) };

        let path_c = CString::new(db_path.to_str()?).ok()?;
        let mut db: *mut core::ffi::c_void = ptr::null_mut();
        if unsafe { sqlite3_open_v2(path_c.as_ptr(), &mut db, SQLITE_OPEN_READONLY, ptr::null()) } != SQLITE_OK
            || db.is_null()
        {
            if !db.is_null() {
                unsafe { sqlite3_close(db) };
            }
            return None;
        }

        let sql = CString::new("SELECT value FROM ItemTable WHERE key = 'antigravityUnifiedStateSync.userStatus'").ok()?;
        let mut stmt: *mut core::ffi::c_void = ptr::null_mut();
        let mut val_out = None;
        if unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut stmt, ptr::null_mut()) } == SQLITE_OK
            && !stmt.is_null()
        {
            if unsafe { sqlite3_step(stmt) } == SQLITE_ROW {
                let p = unsafe { sqlite3_column_text(stmt, 0) };
                let len = unsafe { sqlite3_column_bytes(stmt, 0) };
                if !p.is_null() && len > 0 {
                    let slice = unsafe { std::slice::from_raw_parts(p, len as usize) };
                    val_out = Some(String::from_utf8_lossy(slice).to_string());
                }
            }
            unsafe { sqlite3_finalize(stmt) };
        }
        unsafe { sqlite3_close(db) };
        val_out
    })();

    unsafe { FreeLibrary(hmod) };
    result
}

#[cfg(not(windows))]
fn read_vscdb_value(_db_path: &Path) -> Option<String> {
    None
}

fn pid_alive(pid: u32) -> bool {
    if env::var("ANTIGRAVITY_DAEMON_SKIP_PID_CHECK").as_deref() == Ok("1") {
        return true;
    }
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return false;
        }
        let mut code: u32 = 0;
        let ok = unsafe { GetExitCodeProcess(handle, &mut code) };
        unsafe { CloseHandle(handle) };
        ok != 0 && code == 259 // STILL_ACTIVE
    }
    #[cfg(not(windows))]
    {
        true
    }
}

fn query_ls_endpoint(
    client: &dyn HttpClient,
    scheme: &str,
    port: u16,
    token: &str,
    fallback_secondary: Option<&GeminiWindow>,
    now: i64,
) -> Option<GeminiCache> {
    if port == 0 || token.is_empty() || token.chars().any(char::is_whitespace) {
        return None;
    }
    let base = format!("{scheme}://127.0.0.1:{port}/exa.language_server_pb.LanguageServerService");
    let hdrs = [
        ("x-codeium-csrf-token", token),
        ("Connect-Protocol-Version", "1"),
        ("Content-Type", "application/json"),
    ];
    let payload = br#"{"metadata":{"ideName":"antigravity","extensionName":"antigravity","locale":"en"}}"#;

    let mut ustatus: Option<Value> = None;
    if let Ok(resp) = client.request("POST", &format!("{base}/GetUserStatus"), &hdrs, Some(payload), 2000, true) {
        if resp.status == 200 {
            if let Ok(v) = serde_json::from_slice::<Value>(&resp.body) {
                ustatus = v.get("userStatus").cloned();
            }
        }
    }

    if let Ok(resp) = client.request("POST", &format!("{base}/RetrieveUserQuotaSummary"), &hdrs, Some(b"{}"), 2000, true) {
        if resp.status == 200 {
            if let Ok(v) = serde_json::from_slice::<Value>(&resp.body) {
                if let Some(parsed) = parse_quota_summary(&v, now) {
                    return Some(parsed);
                }
            }
        }
    }

    if let Some(us) = ustatus {
        return parse_ustatus_value(&us, "live", fallback_secondary, now);
    }
    None
}

fn try_daemon_registry(
    client: &dyn HttpClient,
    homes: &[PathBuf],
    fallback_secondary: Option<&GeminiWindow>,
    now: i64,
) -> Option<GeminiCache> {
    let mut dirs = Vec::new();
    if let Ok(custom) = env::var("ANTIGRAVITY_DAEMON_DIR") {
        let t = custom.trim();
        if !t.is_empty() {
            dirs.push(PathBuf::from(t));
        }
    }
    for home in homes {
        dirs.push(home.join(".gemini").join("antigravity").join("daemon"));
    }

    let mut files = Vec::new();
    for dir in dirs {
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("json") {
                    let mtime = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH);
                    files.push((mtime, p));
                }
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));

    for (_, path) in files {
        let Ok(raw) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(info) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let pid = info.get("pid").and_then(Value::as_u64).unwrap_or(0) as u32;
        let token = info.get("csrfToken").and_then(Value::as_str).unwrap_or("");
        if token.is_empty() || !pid_alive(pid) {
            continue;
        }
        let mut endpoints = Vec::new();
        if let Some(p) = info.get("httpsPort").and_then(Value::as_u64) {
            if let Ok(port) = u16::try_from(p) {
                endpoints.push(("https", port));
            }
        }
        if let Some(p) = info.get("httpPort").and_then(Value::as_u64) {
            if let Ok(port) = u16::try_from(p) {
                endpoints.push(("http", port));
            }
        }
        for (scheme, port) in endpoints {
            if let Some(res) = query_ls_endpoint(client, scheme, port, token, fallback_secondary, now) {
                return Some(res);
            }
        }
    }
    None
}

fn try_vscdb(
    vscdb_paths: &[PathBuf],
    cached_live: Option<&GeminiCache>,
    now: i64,
) -> Option<GeminiCache> {
    let fallback_sec = cached_live.map(|c| &c.secondary);
    let cached_ts = cached_live.map(|c| c.fetched_at).unwrap_or(0);
    for db in vscdb_paths {
        if !db.is_file() {
            continue;
        }
        if cached_ts > 0 {
            let mtime_secs = fs::metadata(db)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            if mtime_secs < cached_ts {
                continue;
            }
        }
        if let Some(val) = read_vscdb_value(db) {
            if let Some(res) = decode_vscdb_user_status_base64(&val, fallback_sec, now) {
                return Some(res);
            }
        }
    }
    None
}

fn read_cache(store: &SettingsStore) -> Option<GeminiCache> {
    let raw = fs::read_to_string(store.file_path("gemini_usage.json")).ok()?;
    serde_json::from_str(&raw).ok()
}

fn build_service(store: &SettingsStore, c: &GeminiCache, now: i64) -> ServiceUsage {
    let (u5, r5) = if c.primary.resets_at > 0 && c.primary.resets_at <= now {
        (0, 0)
    } else {
        (c.primary.used_percent, c.primary.resets_at)
    };
    let (u7, r7) = if c.secondary.resets_at > 0 && c.secondary.resets_at <= now {
        (0, 0)
    } else {
        (c.secondary.used_percent, c.secondary.resets_at)
    };
    ServiceUsage {
        name: "Gemini".into(),
        on: true,
        error: String::new(),
        color: GM_OK.into(),
        credits: String::new(),
        windows: vec![
            WindowUsage {
                label: "5h".into(),
                left: (100 - u5).clamp(0, 100),
                color: used_to_color_hex(ServiceId::Gemini, u5).into(),
                resets: format_remaining(r5, now),
                show: store.read_bool("gm5", true),
                pct: store.read_bool("gm5p", true),
            },
            WindowUsage {
                label: "1w".into(),
                left: (100 - u7).clamp(0, 100),
                color: used_to_color_hex(ServiceId::Gemini, u7).into(),
                resets: format_remaining(r7, now),
                show: store.read_bool("gm7", true),
                pct: store.read_bool("gm7p", true),
            },
        ],
    }
}

pub fn fetch_gemini(
    store: &SettingsStore,
    client: &dyn HttpClient,
    homes: &[PathBuf],
    vscdb_paths: &[PathBuf],
    force: bool,
    now: i64,
) -> ServiceUsage {
    let iv_secs = (store.interval_minutes() as i64) * 60;
    let cached = read_cache(store);
    let cached_live = cached.as_ref().filter(|c| c.source == "live");

    if !force {
        if let Some(c) = &cached {
            if now - c.fetched_at < iv_secs {
                return build_service(store, c, now);
            }
        }
    }

    if let Ok(test_json) = env::var("GEMINI_USAGE_TEST_JSON") {
        if let Ok(raw) = fs::read_to_string(test_json) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                let parsed = if v.get("response").is_some() || v.get("groups").is_some() {
                    parse_quota_summary(&v, now)
                } else if let Some(us) = v.get("userStatus") {
                    parse_ustatus_value(us, "fixture", cached_live.map(|c| &c.secondary), now)
                } else {
                    None
                };
                if let Some(mut c) = parsed {
                    c.source = "fixture".into();
                    return build_service(store, &c, now);
                }
            }
        }
    }

    let fetched = try_daemon_registry(client, homes, cached_live.map(|c| &c.secondary), now)
        .or_else(|| try_vscdb(vscdb_paths, cached_live, now));

    if let Some(c) = fetched {
        if let Ok(bytes) = serde_json::to_vec(&c) {
            let _ = write_atomic(&store.file_path("gemini_usage.json"), &bytes);
        }
        return build_service(store, &c, now);
    }

    if let Some(c) = &cached {
        return build_service(store, c, now);
    }

    ServiceUsage {
        name: "Gemini".into(),
        on: true,
        error: ERR_WAIT.into(),
        color: GM_OK.into(),
        credits: String::new(),
        windows: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::http::HttpResponse;

    struct MockDaemon;
    impl HttpClient for MockDaemon {
        fn request(
            &self,
            _method: &str,
            url: &str,
            _headers: &[(&str, &str)],
            _body: Option<&[u8]>,
            _timeout_ms: u32,
            allow_loopback_insecure_tls: bool,
        ) -> Result<HttpResponse, String> {
            assert!(allow_loopback_insecure_tls);
            if url.ends_with("/GetUserStatus") {
                Ok(HttpResponse {
                    status: 200,
                    body: br#"{"userStatus":{"userTier":{"name":"Google AI Ultra"}}}"#.to_vec(),
                })
            } else {
                Ok(HttpResponse {
                    status: 200,
                    body: br#"{"response":{"groups":[{"displayName":"Gemini Models","buckets":[{"bucketId":"gemini-weekly","window":"weekly","remainingFraction":0.84,"resetTime":"2027-01-25T00:00:00Z"}]}]}}"#.to_vec(),
                })
            }
        }
    }

    #[test]
    fn gemini_daemon_rpc_synthesizes_5h_before_1w() {
        let base = std::env::temp_dir().join(format!("aib-gemini-daemon-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let daemon_dir = base.join("home").join(".gemini").join("antigravity").join("daemon");
        fs::create_dir_all(&daemon_dir).unwrap();
        fs::write(
            daemon_dir.join("hub.json"),
            r#"{"pid":1234,"csrfToken":"secret","httpsPort":54321}"#,
        )
        .unwrap();
        env::set_var("ANTIGRAVITY_DAEMON_SKIP_PID_CHECK", "1");
        let store = SettingsStore::new(base.join("cfg"));
        let svc = fetch_gemini(&store, &MockDaemon, &[base.join("home")], &[], true, 1_800_000_000);
        assert!(svc.error.is_empty());
        assert_eq!(svc.windows.len(), 2);
        assert_eq!(svc.windows[0].label, "5h");
        assert_eq!(svc.windows[0].left, 100);
        assert_eq!(svc.windows[1].label, "1w");
        assert_eq!(svc.windows[1].left, 84);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn gemini_decodes_double_base64_vscdb_protobuf() {
        let now = 1_800_000_000i64;
        let mut inner = Vec::new();
        inner.extend_from_slice(&[0u8; 40]);
        inner.extend_from_slice(b"Gemini 4 Carbon (High)");
        inner.extend_from_slice(b"z\r\r");
        inner.extend_from_slice(&0.65f32.to_le_bytes());
        // Varint for future reset timestamp
        let mut ts = (now + 7200) as u64;
        inner.extend_from_slice(&[0x12, 0x06, 0x08]);
        while ts >= 0x80 {
            inner.push((ts as u8 & 0x7f) | 0x80);
            ts >>= 7;
        }
        inner.push(ts as u8);
        inner.extend_from_slice(&[0u8; 48]);

        let inner_b64 = BASE64.encode(&inner);
        let mut outer = vec![0x01, 0x02];
        outer.extend_from_slice(inner_b64.as_bytes());
        let outer_b64 = BASE64.encode(&outer);

        let parsed = decode_vscdb_user_status_base64(&outer_b64, None, now).unwrap();
        assert_eq!(parsed.source, "state.vscdb");
        assert_eq!(parsed.primary.label, "5h");
        assert_eq!(parsed.primary.used_percent, 35);
        assert_eq!(parsed.secondary.label, "1w");
    }
}
