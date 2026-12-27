use serde::{Deserialize, Serialize};

use crate::palette::parse_hex_rgb;
use crate::settings::SettingsStore;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub latest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowUsage {
    pub label: String,
    pub left: i32,
    pub color: String,
    pub resets: String,
    pub show: bool,
    pub pct: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceUsage {
    pub name: String,
    pub on: bool,
    pub error: String,
    pub color: String,
    pub credits: String,
    pub windows: Vec<WindowUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSettings {
    pub claude_on: u8,
    pub c5: u8,
    pub c5p: u8,
    pub c7: u8,
    pub c7p: u8,
    pub codex_on: u8,
    pub cx5: u8,
    pub cx5p: u8,
    pub cx7: u8,
    pub cx7p: u8,
    pub gemini_on: u8,
    pub gm5: u8,
    pub gm5p: u8,
    pub gm7: u8,
    pub gm7p: u8,
    pub iv: u32,
    pub cmp: u8,
}

impl UsageSettings {
    pub fn from_store(store: &SettingsStore) -> Self {
        let b = |k: &str, d: bool| u8::from(store.read_bool(k, d));
        Self {
            claude_on: b("claude_on", true),
            c5: b("c5", true),
            c5p: b("c5p", true),
            c7: b("c7", true),
            c7p: b("c7p", true),
            codex_on: b("codex_on", true),
            cx5: b("cx5", true),
            cx5p: b("cx5p", true),
            cx7: b("cx7", true),
            cx7p: b("cx7p", true),
            gemini_on: b("gemini_on", true),
            gm5: b("gm5", true),
            gm5p: b("gm5p", true),
            gm7: b("gm7", true),
            gm7p: b("gm7p", true),
            iv: store.interval_minutes(),
            cmp: b("cmp", false),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub version: String,
    pub update: UpdateInfo,
    pub updated: String,
    pub settings: UsageSettings,
    pub services: Vec<ServiceUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub service: String,
    pub label: String,
    pub left: i32,
    pub color: (u8, u8, u8),
    pub resets: String,
    pub pct: bool,
}

pub fn build_rows_and_errors(usage: &Usage, store: &SettingsStore) -> (Vec<Row>, Vec<String>) {
    let cl_on = store.read_bool("claude_on", true);
    let c5 = cl_on && store.read_bool("c5", true);
    let c5p = store.read_bool("c5p", true);
    let c7 = cl_on && store.read_bool("c7", true);
    let c7p = store.read_bool("c7p", true);

    let cx_on = store.read_bool("codex_on", true);
    let cx5 = cx_on && store.read_bool("cx5", true);
    let cx5p = store.read_bool("cx5p", true);
    let cx7 = cx_on && store.read_bool("cx7", true);
    let cx7p = store.read_bool("cx7p", true);

    let gm_on = store.read_bool("gemini_on", true);
    let gm5 = gm_on && store.read_bool("gm5", true);
    let gm5p = store.read_bool("gm5p", true);
    let gm7 = gm_on && store.read_bool("gm7", true);
    let gm7p = store.read_bool("gm7p", true);

    let mut rows = Vec::new();
    let mut errors = Vec::new();

    for s in &usage.services {
        let s_on = match s.name.as_str() {
            "Claude" => cl_on && (c5 || c7),
            "Codex" => cx_on && (cx5 || cx7),
            "Gemini" => gm_on && (gm5 || gm7),
            _ => s.on,
        };
        if !s_on {
            continue;
        }
        if !s.error.is_empty() {
            errors.push(format!("{}: {}", s.name, s.error));
            continue;
        }
        let mut ordered = s.windows.clone();
        ordered.sort_by_key(|w| if w.label == "5h" { 0 } else { 1 });

        for w in ordered {
            let disp_label = if w.label == "7d" || w.label == "1w" {
                "1w"
            } else {
                w.label.as_str()
            };
            let (show, pct) = match (s.name.as_str(), disp_label) {
                ("Claude", "5h") => (c5, c5p),
                ("Claude", "1w") => (c7, c7p),
                ("Codex", "5h") => (cx5, cx5p),
                ("Codex", "1w") => (cx7, cx7p),
                ("Gemini", "5h") => (gm5, gm5p),
                ("Gemini", "1w") => (gm7, gm7p),
                _ => (w.show, w.pct),
            };
            if !show || w.left < 0 {
                continue;
            }
            rows.push(Row {
                service: s.name.clone(),
                label: disp_label.to_string(),
                left: w.left.clamp(0, 100),
                color: parse_hex_rgb(&w.color),
                resets: w.resets,
                pct,
            });
        }
    }

    if rows.is_empty() && errors.is_empty() {
        errors.push("Nothing selected — right-click for settings".to_string());
    }

    (rows, errors)
}
