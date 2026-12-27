use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::model::{ServiceUsage, WindowUsage};
use crate::palette::{format_remaining, used_to_color_hex, ServiceId, CX_OK};
use crate::providers::http::HttpClient;
use crate::settings::{write_atomic, SettingsStore};

const ENDPOINTS: [&str; 2] = [
    "https://chatgpt.com/backend-api/wham/usage",
    "https://chatgpt.com/backend-api/codex/usage",
];
const REFRESH_URL: &str = "https://auth.openai.com/oauth/token";
const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
const TAIL_BYTES: u64 = 262_144;
const ERR_WAIT: &str = "Waiting for Codex data (run Codex CLI once)";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodexWindow {
    used_percent: i32,
    resets_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodexCache {
    fetched_at: i64,
    primary: CodexWindow,
    secondary: CodexWindow,
    credits: String,
}

fn as_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn parse_window(w: &Value, now: i64) -> Option<(i32, i64, i64)> {
    if w.is_null() || !w.is_object() {
        return None;
    }
    let used = w
        .get("used_percent")
        .or_else(|| w.get("utilization"))
        .and_then(as_f64)
        .unwrap_or(0.0);
    let mins = w
        .get("window_minutes")
        .and_then(as_f64)
        .or_else(|| w.get("limit_window_seconds").and_then(as_f64).map(|s| s / 60.0))
        .or_else(|| w.get("window_seconds").and_then(as_f64).map(|s| s / 60.0))
        .unwrap_or(0.0) as i64;
    let resets_at = w
        .get("resets_at")
        .or_else(|| w.get("reset_at"))
        .and_then(as_f64)
        .map(|x| x as i64)
        .or_else(|| {
            w.get("resets_in_seconds")
                .and_then(as_f64)
                .map(|s| now + s as i64)
        })
        .unwrap_or(0);
    let mut used_pct = used.round().clamp(0.0, 100.0) as i32;
    let mut rts = resets_at;
    if rts > 0 && rts <= now {
        used_pct = 0;
        rts = 0;
    }
    Some((used_pct, mins, rts))
}

fn extract_credits(root: &Value, snap: &Value) -> String {
    let cred = snap.get("credits").or_else(|| root.get("credits"));
    let Some(c) = cred else {
        return String::new();
    };
    if let Some(bal) = c.get("balance").and_then(as_f64) {
        if bal > 0.0 {
            return format!("Credits: ${bal:.2}");
        }
    }
    String::new()
}

pub fn normalize_codex_value(root: &Value, now: i64) -> Option<(i32, i64, i32, i64, String)> {
    let snap = if let Some(arr) = root.get("rate_limits").and_then(Value::as_array) {
        arr.iter()
            .find(|item| item.get("limit_id").and_then(Value::as_str) == Some("codex"))
            .or_else(|| arr.first())
            .unwrap_or(root)
    } else if let Some(obj) = root.get("rate_limits").filter(|v| v.is_object()) {
        obj
    } else if let Some(obj) = root.get("rate_limit").filter(|v| v.is_object()) {
        obj
    } else {
        root
    };

    let p = snap
        .get("primary")
        .or_else(|| snap.get("primary_window"))
        .or_else(|| root.get("primary"))
        .or_else(|| root.get("primary_window"))
        .or_else(|| root.get("rate_limit").and_then(|r| r.get("primary_window")))
        .and_then(|w| parse_window(w, now));
    let s = snap
        .get("secondary")
        .or_else(|| snap.get("secondary_window"))
        .or_else(|| root.get("secondary"))
        .or_else(|| root.get("secondary_window"))
        .or_else(|| root.get("rate_limit").and_then(|r| r.get("secondary_window")))
        .and_then(|w| parse_window(w, now));

    if p.is_none() && s.is_none() {
        return None;
    }

    // ATLAS.md §1: Always emit 5h -> 1w (even if 5h or 1w is unused / 100% left).
    let (w5, w7) = match (p, s) {
        (Some(a), Some(b)) => {
            if a.1 >= 1440 && b.1 < 1440 {
                (b, a)
            } else {
                (a, b)
            }
        }
        (Some(a), None) => {
            if a.1 >= 1440 {
                ((0, 300, 0), a)
            } else {
                (a, (0, 10080, 0))
            }
        }
        (None, Some(b)) => {
            if b.1 >= 1440 {
                ((0, 300, 0), b)
            } else {
                (b, (0, 10080, 0))
            }
        }
        (None, None) => return None,
    };

    Some((w5.0, w5.2, w7.0, w7.2, extract_credits(root, snap)))
}

fn read_auth(auth_path: &Path) -> Option<(String, String, String)> {
    let raw = fs::read_to_string(auth_path).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let token = v
        .get("tokens")
        .and_then(|t| t.get("access_token"))
        .or_else(|| v.get("access_token"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let account_id = v
        .get("tokens")
        .and_then(|t| t.get("account_id"))
        .or_else(|| v.get("account_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let refresh_token = v
        .get("tokens")
        .and_then(|t| t.get("refresh_token"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if token.is_empty() {
        None
    } else {
        Some((token, account_id, refresh_token))
    }
}

fn refresh_auth_token(auth_path: &Path, client: &dyn HttpClient, refresh_token: &str) -> Option<String> {
    if refresh_token.is_empty() {
        return None;
    }
    let payload = json!({
        "client_id": CLIENT_ID,
        "grant_type": "refresh_token",
        "refresh_token": refresh_token,
    })
    .to_string();
    let resp = client
        .request(
            "POST",
            REFRESH_URL,
            &[("Content-Type", "application/json")],
            Some(payload.as_bytes()),
            8000,
            false,
        )
        .ok()?;
    if resp.status != 200 {
        return None;
    }
    let v: Value = serde_json::from_slice(&resp.body).ok()?;
    let new_at = v.get("access_token").and_then(Value::as_str)?.trim().to_string();
    if new_at.is_empty() {
        return None;
    }
    let new_rt = v.get("refresh_token").and_then(Value::as_str).unwrap_or("");
    let new_id = v.get("id_token").and_then(Value::as_str).unwrap_or("");

    if let Ok(existing) = fs::read_to_string(auth_path) {
        if let Ok(mut doc) = serde_json::from_str::<Value>(&existing) {
            if let Some(tokens) = doc.get_mut("tokens").and_then(Value::as_object_mut) {
                tokens.insert("access_token".into(), Value::String(new_at.clone()));
                if !new_rt.is_empty() {
                    tokens.insert("refresh_token".into(), Value::String(new_rt.to_string()));
                }
                if !new_id.is_empty() {
                    tokens.insert("id_token".into(), Value::String(new_id.to_string()));
                }
            } else if let Some(obj) = doc.as_object_mut() {
                obj.insert("access_token".into(), Value::String(new_at.clone()));
            }
            if let Ok(serialized) = serde_json::to_vec_pretty(&doc) {
                let _ = write_atomic(auth_path, &serialized);
            }
        }
    }
    Some(new_at)
}

fn fetch_live(
    homes: &[PathBuf],
    client: &dyn HttpClient,
    now: i64,
) -> Option<(i32, i64, i32, i64, String)> {
    for home in homes {
        let auth_path = home.join(".codex").join("auth.json");
        let Some((mut token, account_id, refresh_token)) = read_auth(&auth_path) else {
            continue;
        };
        for endpoint in ENDPOINTS {
            let mut auth_val = format!("Bearer {}", token.replace(['\r', '\n'], ""));
            let mut hdrs = vec![
                ("Authorization", auth_val.as_str()),
                ("Accept", "application/json"),
                ("User-Agent", "codex-cli"),
            ];
            let acct_clean = account_id.replace(['\r', '\n'], "");
            if !acct_clean.is_empty() {
                hdrs.push(("ChatGPT-Account-Id", acct_clean.as_str()));
            }

            let mut resp = client.request("GET", endpoint, &hdrs, None, 8000, false).ok();
            if let Some(r) = &resp {
                if r.status == 401 {
                    if let Some(new_tok) = refresh_auth_token(&auth_path, client, &refresh_token) {
                        token = new_tok;
                        auth_val = format!("Bearer {}", token.replace(['\r', '\n'], ""));
                        let mut retry_hdrs = vec![
                            ("Authorization", auth_val.as_str()),
                            ("Accept", "application/json"),
                            ("User-Agent", "codex-cli"),
                        ];
                        if !acct_clean.is_empty() {
                            retry_hdrs.push(("ChatGPT-Account-Id", acct_clean.as_str()));
                        }
                        resp = client
                            .request("GET", endpoint, &retry_hdrs, None, 8000, false)
                            .ok();
                    }
                }
            }

            if let Some(r) = resp {
                if r.status == 200 {
                    if let Ok(v) = serde_json::from_slice::<Value>(&r.body) {
                        if let Some(norm) = normalize_codex_value(&v, now) {
                            return Some(norm);
                        }
                    }
                }
            }
        }
    }
    None
}

fn collect_rollout_files(dir: &Path, out: &mut Vec<(std::time::SystemTime, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rollout_files(&path, out);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with("rollout-") && name.ends_with(".jsonl") {
                let mtime = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                out.push((mtime, path));
            }
        }
    }
}

fn fetch_rollout(homes: &[PathBuf], now: i64) -> Option<(i32, i64, i32, i64, String)> {
    let mut files = Vec::new();
    for home in homes {
        let sessions = home.join(".codex").join("sessions");
        if sessions.is_dir() {
            collect_rollout_files(&sessions, &mut files);
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));

    for (_, path) in files.into_iter().take(20) {
        let Ok(mut f) = File::open(&path) else {
            continue;
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len > TAIL_BYTES {
            let _ = f.seek(SeekFrom::Start(len - TAIL_BYTES));
        }
        let mut buf = String::new();
        if f.read_to_string(&mut buf).is_err() {
            continue;
        }
        for line in buf.lines().rev() {
            let t = line.trim();
            if !t.starts_with('{') || !t.contains("rate_limits") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(t) else {
                continue;
            };
            let rl = match (v.get("type").and_then(Value::as_str), v.get("payload")) {
                (Some("event_msg"), Some(p))
                    if p.get("type").and_then(Value::as_str) == Some("token_count") =>
                {
                    p.get("rate_limits")
                }
                (Some("token_count"), _) => v.get("rate_limits"),
                _ => None,
            };
            if let Some(rate_limits) = rl.filter(|x| !x.is_null()) {
                if let Some(norm) = normalize_codex_value(rate_limits, now) {
                    return Some(norm);
                }
            }
        }
    }
    None
}

fn read_cache(store: &SettingsStore) -> Option<CodexCache> {
    let raw = fs::read_to_string(store.file_path("codex_usage.json")).ok()?;
    serde_json::from_str(&raw).ok()
}

fn build_service(
    store: &SettingsStore,
    u5: i32,
    r5: i64,
    u7: i32,
    r7: i64,
    credits: &str,
    now: i64,
) -> ServiceUsage {
    let (u5, r5) = if r5 > 0 && r5 <= now { (0, 0) } else { (u5, r5) };
    let (u7, r7) = if r7 > 0 && r7 <= now { (0, 0) } else { (u7, r7) };
    let rem5 = (100 - u5).clamp(0, 100);
    let rem7 = (100 - u7).clamp(0, 100);
    ServiceUsage {
        name: "Codex".into(),
        on: true,
        error: String::new(),
        color: CX_OK.into(),
        credits: credits.to_string(),
        windows: vec![
            WindowUsage {
                label: "5h".into(),
                left: rem5,
                color: used_to_color_hex(ServiceId::Codex, u5).into(),
                resets: format_remaining(r5, now),
                show: store.read_bool("cx5", true),
                pct: store.read_bool("cx5p", true),
            },
            WindowUsage {
                label: "1w".into(),
                left: rem7,
                color: used_to_color_hex(ServiceId::Codex, u7).into(),
                resets: format_remaining(r7, now),
                show: store.read_bool("cx7", true),
                pct: store.read_bool("cx7p", true),
            },
        ],
    }
}

pub fn fetch_codex(
    store: &SettingsStore,
    client: &dyn HttpClient,
    homes: &[PathBuf],
    force: bool,
    now: i64,
) -> ServiceUsage {
    let iv_secs = (store.interval_minutes() as i64) * 60;
    let cached = read_cache(store);
    if !force {
        if let Some(c) = &cached {
            if now - c.fetched_at < iv_secs {
                return build_service(
                    store,
                    c.primary.used_percent,
                    c.primary.resets_at,
                    c.secondary.used_percent,
                    c.secondary.resets_at,
                    &c.credits,
                    now,
                );
            }
        }
    }

    if let Some((u5, r5, u7, r7, credits)) =
        fetch_live(homes, client, now).or_else(|| fetch_rollout(homes, now))
    {
        let cache = CodexCache {
            fetched_at: now,
            primary: CodexWindow {
                used_percent: u5,
                resets_at: r5,
            },
            secondary: CodexWindow {
                used_percent: u7,
                resets_at: r7,
            },
            credits: credits.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&cache) {
            let _ = write_atomic(&store.file_path("codex_usage.json"), &bytes);
        }
        return build_service(store, u5, r5, u7, r7, &credits, now);
    }

    if let Some(c) = &cached {
        return build_service(
            store,
            c.primary.used_percent,
            c.primary.resets_at,
            c.secondary.used_percent,
            c.secondary.resets_at,
            &c.credits,
            now,
        );
    }

    ServiceUsage {
        name: "Codex".into(),
        on: true,
        error: ERR_WAIT.into(),
        color: CX_OK.into(),
        credits: String::new(),
        windows: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::http::HttpResponse;
    use std::sync::Mutex;

    struct SeqClient(Mutex<Vec<Result<HttpResponse, String>>>);
    impl HttpClient for SeqClient {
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
    fn codex_live_401_refresh_and_weekly_synthesis() {
        let base = std::env::temp_dir().join(format!("aib-codex-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = base.join("home");
        fs::create_dir_all(home.join(".codex")).unwrap();
        let auth_path = home.join(".codex").join("auth.json");
        fs::write(
            &auth_path,
            r#"{"tokens":{"access_token":"old","refresh_token":"rt1","account_id":"acct"}}"#,
        )
        .unwrap();
        let store = SettingsStore::new(base.join("cfg"));
        let now = 1_800_000_000;

        let client = SeqClient(Mutex::new(vec![
            Ok(HttpResponse {
                status: 401,
                body: vec![],
            }),
            Ok(HttpResponse {
                status: 200,
                body: br#"{"access_token":"fresh-at","refresh_token":"rt2"}"#.to_vec(),
            }),
            Ok(HttpResponse {
                status: 200,
                body: br#"{"rate_limit":{"primary_window":{"used_percent":34,"limit_window_seconds":604800,"resets_in_seconds":86400}}}"#.to_vec(),
            }),
        ]));

        let svc = fetch_codex(&store, &client, &[home.clone()], true, now);
        assert!(svc.error.is_empty());
        assert_eq!(svc.windows.len(), 2);
        assert_eq!(svc.windows[0].label, "5h");
        assert_eq!(svc.windows[0].left, 100);
        assert_eq!(svc.windows[1].label, "1w");
        assert_eq!(svc.windows[1].left, 66);

        let updated_auth = fs::read_to_string(auth_path).unwrap();
        assert!(updated_auth.contains("fresh-at"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn codex_rollout_tail_fallback() {
        let base = std::env::temp_dir().join(format!("aib-codex-rollout-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let sess = base.join("home").join(".codex").join("sessions");
        fs::create_dir_all(&sess).unwrap();
        fs::write(
            sess.join("rollout-2026.jsonl"),
            "{\"type\":\"hello\"}\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\",\"rate_limits\":{\"primary\":{\"used_percent\":12,\"window_minutes\":300},\"secondary\":{\"used_percent\":45,\"window_minutes\":10080}}}}\n",
        )
        .unwrap();
        let store = SettingsStore::new(base.join("cfg"));
        let client = SeqClient(Mutex::new(vec![]));
        let svc = fetch_codex(&store, &client, &[base.join("home")], true, 1_800_000_000);
        assert!(svc.error.is_empty());
        assert_eq!(svc.windows[0].left, 88);
        assert_eq!(svc.windows[1].left, 55);
        let _ = fs::remove_dir_all(&base);
    }
}
