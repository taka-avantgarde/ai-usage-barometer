pub mod claude;
pub mod codex;
pub mod gemini;
pub mod http;
pub mod paths;
pub mod updater;

use crate::model::{ServiceUsage, UpdateInfo, Usage, UsageSettings};
use crate::palette::{format_clock_hms, now_epoch, APP_VERSION};
use crate::providers::http::HttpClient;
use crate::settings::SettingsStore;

pub fn fetch_all(
    store: &SettingsStore,
    client: &dyn HttpClient,
    force: bool,
    check_updates: bool,
) -> Usage {
    let now = now_epoch();
    let homes = paths::candidate_homes();
    let vscdb_paths = paths::candidate_vscdb_paths(&homes);

    let cl_on = store.read_bool("claude_on", true);
    let cl_active = cl_on && (store.read_bool("c5", true) || store.read_bool("c7", true));
    let cx_on = store.read_bool("codex_on", true);
    let cx_active = cx_on && (store.read_bool("cx5", true) || store.read_bool("cx7", true));
    let gm_on = store.read_bool("gemini_on", true);
    let gm_active = gm_on && (store.read_bool("gm5", true) || store.read_bool("gm7", true));

    let claude_svc = if cl_active {
        claude::fetch_claude(store, client, &homes, force, now)
    } else {
        ServiceUsage {
            name: "Claude".into(),
            on: false,
            error: String::new(),
            color: crate::palette::CL_OK.into(),
            credits: String::new(),
            windows: vec![],
        }
    };

    let codex_svc = if cx_active {
        codex::fetch_codex(store, client, &homes, force, now)
    } else {
        ServiceUsage {
            name: "Codex".into(),
            on: false,
            error: String::new(),
            color: crate::palette::CX_OK.into(),
            credits: String::new(),
            windows: vec![],
        }
    };

    let gemini_svc = if gm_active {
        gemini::fetch_gemini(store, client, &homes, &vscdb_paths, force, now)
    } else {
        ServiceUsage {
            name: "Gemini".into(),
            on: false,
            error: String::new(),
            color: crate::palette::GM_OK.into(),
            credits: String::new(),
            windows: vec![],
        }
    };

    let update = if check_updates {
        updater::check_latest_release(store, client, force, now)
    } else {
        UpdateInfo {
            available: false,
            latest: String::new(),
        }
    };

    Usage {
        version: APP_VERSION.to_string(),
        update,
        updated: format_clock_hms(now),
        settings: UsageSettings::from_store(store),
        services: vec![claude_svc, codex_svc, gemini_svc],
    }
}
