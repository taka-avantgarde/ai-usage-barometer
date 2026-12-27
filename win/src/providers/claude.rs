use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::model::{ServiceUsage, WindowUsage};
use crate::palette::{format_remaining, parse_iso_epoch, used_to_color_hex, ServiceId, CL_OK};
use crate::providers::http::HttpClient;
use crate::settings::{write_atomic, SettingsStore};

const ENDPOINT: &str = "https://api.anthropic.com/api/oauth/usage";
const BETA_HEADER: &str = "oauth-2025-04-20";

const ERR_NOCRED: &str = "Credentials not found";
const ERR_REAUTH: &str = "Sign in to Claude Code again";
const ERR_RATELIMIT: &str = "Rate limited — retrying soon";
const ERR_BADFMT: &str = "Unexpected API format";

#[derive(Debug, Clone)]
struct ClaudeCache {
    fetched_at: i64,
    u5: String,
    u7: String,
    r5: String,
    r7: String,
}

fn read_tsv_cache(store: &SettingsStore) -> Option<ClaudeCache> {
    let raw = fs::read_to_string(store.file_path("claude.tsv")).ok()?;
    let line = raw.lines().next()?.trim_end_matches('\r');
    let mut parts = line.split('\t');
    let fetched_at = parts.next()?.parse::<i64>().ok()?;
    let u5 = parts.next().unwrap_or("").to_string();
    let u7 = parts.next().unwrap_or("").to_string();
    let r5 = parts.next().unwrap_or("").to_string();
    let r7 = parts.next().unwrap_or("").to_string();
    if u5.is_empty() && u7.is_empty() {
        return None;
    }
    Some(ClaudeCache {
        fetched_at,
        u5,
        u7,
        r5,
        r7,
    })
}

fn write_tsv_cache(store: &SettingsStore, c: &ClaudeCache) {
    let line = format!("{}\t{}\t{}\t{}\t{}\n", c.fetched_at, c.u5, c.u7, c.r5, c.r7);
    let _ = write_atomic(&store.file_path("claude.tsv"), line.as_bytes());
}

fn read_attempt(store: &SettingsStore) -> (i64, String) {
    let Ok(raw) = fs::read_to_string(store.file_path("claude.attempt")) else {
        return (0, String::new());
    };
    let line = raw.lines().next().unwrap_or("").trim_end_matches('\r');
    let mut parts = line.splitn(2, '\t');
    let retry_at = parts.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let err = parts.next().unwrap_or("").to_string();
    (retry_at, err)
}

fn write_attempt(store: &SettingsStore, retry_at: i64, err: &str) {
    let _ = write_atomic(
        &store.file_path("claude.attempt"),
        format!("{retry_at}\t{err}\n").as_bytes(),
    );
}

fn to_pct(raw: &str) -> i32 {
    let Ok(v) = raw.trim().parse::<f64>() else {
        return -1;
    };
    let pct = if v > 0.0 && v < 1.0 { v * 100.0 } else { v };
    pct.round().clamp(0.0, 100.0) as i32
}

fn json_num_to_str(v: &Value) -> String {
    match v {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_string(),
        _ => String::new(),
    }
}

fn extract_access_token(json_str: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json_str).ok()?;
    if let Some(tok) = v
        .get("claudeAiOauth")
        .and_then(|o| o.get("accessToken"))
        .and_then(Value::as_str)
    {
        if !tok.trim().is_empty() {
            return Some(tok.trim().to_string());
        }
    }
    if let Some(tok) = v.get("accessToken").and_then(Value::as_str) {
        if !tok.trim().is_empty() {
            return Some(tok.trim().to_string());
        }
    }
    None
}

#[cfg(windows)]
fn read_windows_credential_json() -> Option<String> {
    use std::ptr;
    use windows_sys::Win32::Security::Credentials::{
        CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
    };

    let target: Vec<u16> = "Claude Code-credentials"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut cred_ptr: *mut CREDENTIALW = ptr::null_mut();
    let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
    if ok == 0 || cred_ptr.is_null() {
        return None;
    }
    let result = unsafe {
        let cred = &*cred_ptr;
        if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
            None
        } else {
            let bytes = std::slice::from_raw_parts(
                cred.CredentialBlob,
                cred.CredentialBlobSize as usize,
            );
            let as_utf8 = String::from_utf8_lossy(bytes).trim_end_matches('\0').to_string();
            if extract_access_token(&as_utf8).is_some() {
                Some(as_utf8)
            } else if bytes.len() % 2 == 0 {
                let u16s: Vec<u16> = bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                let as_utf16 = String::from_utf16_lossy(&u16s).trim_end_matches('\0').to_string();
                Some(as_utf16)
            } else {
                Some(as_utf8)
            }
        }
    };
    unsafe {
        CredFree(cred_ptr as *mut core::ffi::c_void);
    }
    result
}

fn find_access_token(homes: &[PathBuf]) -> Option<String> {
    if let Ok(raw) = std::env::var("CLAUDE_CREDENTIALS_JSON") {
        if let Some(tok) = extract_access_token(&raw) {
            return Some(tok);
        }
    }
    #[cfg(windows)]
    if let Some(raw) = read_windows_credential_json() {
        if let Some(tok) = extract_access_token(&raw) {
            return Some(tok);
        }
    }
    for home in homes {
        let cred_file = home.join(".claude").join(".credentials.json");
        if let Ok(raw) = fs::read_to_string(cred_file) {
            if let Some(tok) = extract_access_token(&raw) {
                return Some(tok);
            }
        }
    }
    None
}

fn read_statusline_fallback(homes: &[PathBuf], now: i64) -> Option<(i32, i32, String, String)> {
    for home in homes {
        let path = home
            .join(".cache")
            .join("ai-usage-barometer")
            .join("claude-statusline.json");
        let Ok(raw) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let f5 = v.get("five_hour");
        let f7 = v.get("seven_day");
        let mut p5 = f5
            .and_then(|o| o.get("used_percentage"))
            .map(json_num_to_str)
            .map(|s| to_pct(&s))
            .unwrap_or(-1);
        let mut p7 = f7
            .and_then(|o| o.get("used_percentage"))
            .map(json_num_to_str)
            .map(|s| to_pct(&s))
            .unwrap_or(-1);
        let mut r5 = f5
            .and_then(|o| o.get("resets_at"))
            .map(json_num_to_str)
            .unwrap_or_default();
        let mut r7 = f7
            .and_then(|o| o.get("resets_at"))
            .map(json_num_to_str)
            .unwrap_or_default();
        if p5 < 0 && p7 < 0 {
            continue;
        }
        if let Some(e) = parse_iso_epoch(&r5) {
            if e <= now {
                p5 = 0;
                r5.clear();
            }
        }
        if let Some(e) = parse_iso_epoch(&r7) {
            if e <= now {
                p7 = 0;
                r7.clear();
            }
        }
        return Some((p5.max(0), p7.max(0), r5, r7));
    }
    None
}

fn build_service(
    store: &SettingsStore,
    p5: i32,
    p7: i32,
    r5: &str,
    r7: &str,
    err: &str,
    now: i64,
) -> ServiceUsage {
    if !err.is_empty() {
        return ServiceUsage {
            name: "Claude".into(),
            on: true,
            error: err.to_string(),
            color: CL_OK.into(),
            credits: String::new(),
            windows: vec![],
        };
    }

    let mut u5 = p5;
    let mut reset5 = r5.to_string();
    if u5 >= 0 {
        if let Some(e5) = parse_iso_epoch(&reset5) {
            if e5 <= now {
                u5 = 0;
                reset5.clear();
            }
        }
    }

    let mut u7 = p7;
    let mut reset7 = r7.to_string();
    if u7 >= 0 {
        if let Some(e7) = parse_iso_epoch(&reset7) {
            if e7 <= now {
                u7 = 0;
                reset7.clear();
            }
        }
    }

    let rem5 = if u5 < 0 { -1 } else { 100 - u5 };
    let rem7 = if u7 < 0 { -1 } else { 100 - u7 };
    let c5 = store.read_bool("c5", true);
    let c5p = store.read_bool("c5p", true);
    let c7 = store.read_bool("c7", true);
    let c7p = store.read_bool("c7p", true);

    ServiceUsage {
        name: "Claude".into(),
        on: true,
        error: String::new(),
        color: CL_OK.into(),
        credits: String::new(),
        windows: vec![
            WindowUsage {
                label: "5h".into(),
                left: rem5,
                color: used_to_color_hex(ServiceId::Claude, u5).into(),
                resets: parse_iso_epoch(&reset5)
                    .map(|e| format_remaining(e, now))
                    .unwrap_or_default(),
                show: c5 && rem5 >= 0,
                pct: c5p,
            },
            WindowUsage {
                label: "1w".into(),
                left: rem7,
                color: used_to_color_hex(ServiceId::Claude, u7).into(),
                resets: parse_iso_epoch(&reset7)
                    .map(|e| format_remaining(e, now))
                    .unwrap_or_default(),
                show: c7 && rem7 >= 0,
                pct: c7p,
            },
        ],
    }
}

pub fn fetch_claude(
    store: &SettingsStore,
    client: &dyn HttpClient,
    homes: &[PathBuf],
    force: bool,
    now: i64,
) -> ServiceUsage {
    let iv_secs = (store.interval_minutes() as i64) * 60;
    let cached = read_tsv_cache(store);
    let (retry_at, last_err) = read_attempt(store);

    // Fresh cache hit
    if !force {
        if let Some(c) = &cached {
            if now - c.fetched_at < iv_secs {
                return build_service(store, to_pct(&c.u5), to_pct(&c.u7), &c.r5, &c.r7, "", now);
            }
        }
    }

    // Backoff window
    if now < retry_at && (!force || last_err == ERR_RATELIMIT) {
        if let Some(c) = &cached {
            if last_err != ERR_NOCRED && last_err != ERR_REAUTH {
                return build_service(store, to_pct(&c.u5), to_pct(&c.u7), &c.r5, &c.r7, "", now);
            }
        }
        let msg = if matches!(last_err.as_str(), ERR_NOCRED | ERR_REAUTH) {
            last_err
        } else {
            let mins = (retry_at - now + 59) / 60;
            format!(
                "{} ({mins}m)",
                if last_err.is_empty() {
                    "Retrying soon"
                } else {
                    &last_err
                }
            )
        };
        return build_service(store, -1, -1, "", "", &msg, now);
    }

    let Some(token) = find_access_token(homes) else {
        if let Some((p5, p7, r5, r7)) = read_statusline_fallback(homes, now) {
            return build_service(store, p5, p7, &r5, &r7, "", now);
        }
        let _ = fs::remove_file(store.file_path("claude.tsv"));
        write_attempt(store, now + iv_secs, ERR_NOCRED);
        return build_service(store, -1, -1, "", "", ERR_NOCRED, now);
    };

    let auth_header = format!("Bearer {}", token.replace(['\r', '\n'], ""));
    let headers = [
        ("Authorization", auth_header.as_str()),
        ("anthropic-beta", BETA_HEADER),
        ("Accept", "application/json"),
    ];

    let err: String;
    match client.request("GET", ENDPOINT, &headers, None, 8000, false) {
        Ok(resp) if resp.status == 401 => {
            err = ERR_REAUTH.to_string();
            let _ = fs::remove_file(store.file_path("claude.tsv"));
        }
        Ok(resp) if resp.status == 429 => {
            err = ERR_RATELIMIT.to_string();
        }
        Ok(resp) if resp.status != 200 => {
            err = format!("HTTP {}", resp.status);
        }
        Ok(resp) => {
            if let Ok(v) = serde_json::from_slice::<Value>(&resp.body) {
                let u5 = v
                    .get("five_hour")
                    .and_then(|o| o.get("utilization"))
                    .map(json_num_to_str)
                    .unwrap_or_default();
                let u7 = v
                    .get("seven_day")
                    .and_then(|o| o.get("utilization"))
                    .map(json_num_to_str)
                    .unwrap_or_default();
                let r5 = v
                    .get("five_hour")
                    .and_then(|o| o.get("resets_at"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let r7 = v
                    .get("seven_day")
                    .and_then(|o| o.get("resets_at"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if u5.is_empty() && u7.is_empty() {
                    err = ERR_BADFMT.to_string();
                } else {
                    let _ = fs::remove_file(store.file_path("claude.attempt"));
                    write_tsv_cache(
                        store,
                        &ClaudeCache {
                            fetched_at: now,
                            u5: u5.clone(),
                            u7: u7.clone(),
                            r5: r5.clone(),
                            r7: r7.clone(),
                        },
                    );
                    return build_service(store, to_pct(&u5), to_pct(&u7), &r5, &r7, "", now);
                }
            } else {
                err = ERR_BADFMT.to_string();
            }
        }
        Err(_) => {
            err = "Network error".to_string();
        }
    }

    let backoff = if err == ERR_RATELIMIT { 900 } else { iv_secs };
    write_attempt(store, now + backoff, &err);

    // Preserve last good cache ONLY on transient errors / 429, never on 401 or missing credentials.
    if err != ERR_NOCRED && err != ERR_REAUTH {
        if let Some(c) = &cached {
            return build_service(store, to_pct(&c.u5), to_pct(&c.u7), &c.r5, &c.r7, "", now);
        }
    }

    build_service(store, -1, -1, "", "", &err, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::http::HttpResponse;
    use std::sync::Mutex;

    struct MockClient(Mutex<Vec<Result<HttpResponse, String>>>);

    impl HttpClient for MockClient {
        fn request(
            &self,
            _method: &str,
            _url: &str,
            _headers: &[(&str, &str)],
            _body: Option<&[u8]>,
            _timeout_ms: u32,
            _allow_loopback_insecure_tls: bool,
        ) -> Result<HttpResponse, String> {
            self.0.lock().unwrap().remove(0)
        }
    }

    #[test]
    fn claude_200_401_wipe_and_429_backoff() {
        let base = std::env::temp_dir().join(format!("aib-claude-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = base.join("home");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::write(
            home.join(".claude").join(".credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"tok-test"}}"#,
        )
        .unwrap();
        let store = SettingsStore::new(base.join("cfg"));
        let now = 1_800_000_000;

        // 200 OK writes cache and returns 5h -> 1w
        let ok_body = br#"{"five_hour":{"utilization":0.20,"resets_at":"2027-01-20T00:00:00Z"},"seven_day":{"utilization":0.75,"resets_at":"2027-01-25T00:00:00Z"}}"#;
        let client = MockClient(Mutex::new(vec![
            Ok(HttpResponse {
                status: 200,
                body: ok_body.to_vec(),
            }),
            Ok(HttpResponse {
                status: 429,
                body: Vec::new(),
            }),
            Ok(HttpResponse {
                status: 401,
                body: Vec::new(),
            }),
        ]));

        let s1 = fetch_claude(&store, &client, &[home.clone()], true, now);
        assert!(s1.error.is_empty());
        assert_eq!(s1.windows.len(), 2);
        assert_eq!(s1.windows[0].label, "5h");
        assert_eq!(s1.windows[0].left, 80);
        assert_eq!(s1.windows[0].color, "#C66D28");
        assert_eq!(s1.windows[1].label, "1w");
        assert_eq!(s1.windows[1].left, 25);
        assert_eq!(s1.windows[1].color, "#B65A1E");
        assert!(store.file_path("claude.tsv").exists());

        // 429 preserves last good reading and sets backoff
        let s2 = fetch_claude(&store, &client, &[home.clone()], true, now + 300);
        assert!(s2.error.is_empty());
        assert_eq!(s2.windows[0].left, 80);
        assert!(store.file_path("claude.attempt").exists());

        // 401 immediately deletes claude.tsv and surfaces re-auth error
        let s3 = fetch_claude(&store, &client, &[home], true, now + 1500);
        assert_eq!(s3.error, ERR_REAUTH);
        assert!(!store.file_path("claude.tsv").exists());

        let _ = fs::remove_dir_all(&base);
    }
}
