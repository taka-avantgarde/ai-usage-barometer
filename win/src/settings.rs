use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn default_config_dir() -> PathBuf {
    if let Ok(override_dir) = env::var("AIBAR_CONFIG_DIR") {
        if !override_dir.trim().is_empty() {
            return PathBuf::from(override_dir);
        }
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile).join(".cache").join("claude-codex-bar");
        }
    }
    if let Ok(home) = env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".cache").join("claude-codex-bar");
        }
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("claude-codex-bar");
        }
    }
    PathBuf::from(".cache").join("claude-codex-bar")
}

/// Write a file atomically via a sibling temp file and rename.
pub fn write_atomic(path: &Path, content: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tmp");
    let tmp = path.with_file_name(format!("{file_name}.tmp.{}.{seq}", std::process::id()));
    fs::write(&tmp, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Presence {
    pub menubar: bool, // System tray on Windows
    pub dock: bool,    // Taskbar icon on Windows
    pub float: bool,   // Always-on-top Floating bar
}

impl Presence {
    pub fn load(store: &SettingsStore) -> Self {
        let legacy = store.read("presence", "both");
        let mut p = Self {
            menubar: store.read("p_menu", "0") == "1",
            dock: store.read("p_dock", if legacy == "float" { "0" } else { "1" }) == "1",
            float: store.read("p_float", if legacy == "dock" { "0" } else { "1" }) == "1",
        };
        if !p.menubar && !p.dock && !p.float {
            p.float = true;
        }
        p
    }
}

pub struct SettingsStore {
    dir: PathBuf,
    cache: Mutex<HashMap<String, String>>,
}

impl SettingsStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn default_store() -> Self {
        Self::new(default_config_dir())
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn file_path(&self, key: &str) -> PathBuf {
        self.dir.join(key)
    }

    #[cfg(test)]
    pub fn clear_memory_cache(&self) {
        if let Ok(mut c) = self.cache.lock() {
            c.clear();
        }
    }

    fn should_cache(key: &str) -> bool {
        !matches!(key, "auto_updated_version" | "latest_release")
    }

    pub fn read(&self, key: &str, fallback: &str) -> String {
        let use_cache = Self::should_cache(key);
        if use_cache {
            if let Ok(c) = self.cache.lock() {
                if let Some(cached) = c.get(key) {
                    return if cached.is_empty() {
                        fallback.to_string()
                    } else {
                        cached.clone()
                    };
                }
            }
        }
        let raw = fs::read_to_string(self.file_path(key))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if use_cache {
            if let Ok(mut c) = self.cache.lock() {
                c.insert(key.to_string(), raw.clone());
            }
        }
        if raw.is_empty() {
            fallback.to_string()
        } else {
            raw
        }
    }

    pub fn read_bool(&self, key: &str, fallback: bool) -> bool {
        self.read(key, if fallback { "1" } else { "0" }) == "1"
    }

    pub fn interval_minutes(&self) -> u32 {
        match self.read("iv", "3").parse::<u32>().unwrap_or(3) {
            1 => 1,
            5 => 5,
            _ => 3,
        }
    }

    pub fn write(&self, key: &str, value: &str) {
        let trimmed = value.trim().to_string();
        if Self::should_cache(key) {
            if let Ok(mut c) = self.cache.lock() {
                c.insert(key.to_string(), trimmed.clone());
            }
        }
        let _ = fs::create_dir_all(&self.dir);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o700));
        }
        let _ = write_atomic(&self.file_path(key), format!("{trimmed}\n").as_bytes());
    }

    pub fn write_bool(&self, key: &str, value: bool) {
        self.write(key, if value { "1" } else { "0" });
    }

    pub fn first_run_needed(&self) -> bool {
        ["p_menu", "p_dock", "p_float", "presence"]
            .iter()
            .all(|k| !self.file_path(k).exists())
    }
}

/// Interactive draft matching `SettingsPanelView` bidirectional parent-child cascades.
#[derive(Debug, Clone)]
pub struct DraftSettings {
    pub values: HashMap<String, bool>,
    pub interval: u32,
    pub open_at_login: bool,
}

impl DraftSettings {
    pub fn from_store(store: &SettingsStore, open_at_login: bool) -> Self {
        let cl_on = store.read_bool("claude_on", true);
        let c5 = cl_on && store.read_bool("c5", true);
        let c7 = cl_on && store.read_bool("c7", true);

        let cx_on = store.read_bool("codex_on", true);
        let cx5 = cx_on && store.read_bool("cx5", true);
        let cx7 = cx_on && store.read_bool("cx7", true);

        let gm_on = store.read_bool("gemini_on", true);
        let gm5 = gm_on && store.read_bool("gm5", true);
        let gm7 = gm_on && store.read_bool("gm7", true);

        let p = Presence::load(store);
        let mut values = HashMap::new();
        values.insert("claude_on".into(), c5 || c7);
        values.insert("c5".into(), c5);
        values.insert("c5p".into(), store.read_bool("c5p", true));
        values.insert("c7".into(), c7);
        values.insert("c7p".into(), store.read_bool("c7p", true));

        values.insert("codex_on".into(), cx5 || cx7);
        values.insert("cx5".into(), cx5);
        values.insert("cx5p".into(), store.read_bool("cx5p", true));
        values.insert("cx7".into(), cx7);
        values.insert("cx7p".into(), store.read_bool("cx7p", true));

        values.insert("gemini_on".into(), gm5 || gm7);
        values.insert("gm5".into(), gm5);
        values.insert("gm5p".into(), store.read_bool("gm5p", true));
        values.insert("gm7".into(), gm7);
        values.insert("gm7p".into(), store.read_bool("gm7p", true));

        values.insert("p_menu".into(), p.menubar);
        values.insert("p_dock".into(), p.dock);
        values.insert("p_float".into(), p.float);
        values.insert("notify".into(), store.read_bool("notify", true));

        Self {
            values,
            interval: store.interval_minutes(),
            open_at_login,
        }
    }

    pub fn get(&self, key: &str) -> bool {
        *self.values.get(key).unwrap_or(&false)
    }

    pub fn toggle_key(&mut self, key: &str) {
        let next = !self.get(key);
        self.values.insert(key.to_string(), next);
        match (key, next) {
            ("claude_on", false) => {
                self.values.insert("c5".into(), false);
                self.values.insert("c7".into(), false);
            }
            ("claude_on", true) => {
                self.values.insert("c5".into(), true);
                self.values.insert("c7".into(), true);
            }
            ("codex_on", false) => {
                self.values.insert("cx5".into(), false);
                self.values.insert("cx7".into(), false);
            }
            ("codex_on", true) => {
                self.values.insert("cx5".into(), true);
                self.values.insert("cx7".into(), true);
            }
            ("gemini_on", false) => {
                self.values.insert("gm5".into(), false);
                self.values.insert("gm7".into(), false);
            }
            ("gemini_on", true) => {
                self.values.insert("gm5".into(), true);
                self.values.insert("gm7".into(), true);
            }
            ("c5", true) | ("c7", true) => {
                self.values.insert("claude_on".into(), true);
            }
            ("c5", false) | ("c7", false) => {
                if !self.get("c5") && !self.get("c7") {
                    self.values.insert("claude_on".into(), false);
                }
            }
            ("cx5", true) | ("cx7", true) => {
                self.values.insert("codex_on".into(), true);
            }
            ("cx5", false) | ("cx7", false) => {
                if !self.get("cx5") && !self.get("cx7") {
                    self.values.insert("codex_on".into(), false);
                }
            }
            ("gm5", true) | ("gm7", true) => {
                self.values.insert("gemini_on".into(), true);
            }
            ("gm5", false) | ("gm7", false) => {
                if !self.get("gm5") && !self.get("gm7") {
                    self.values.insert("gemini_on".into(), false);
                }
            }
            ("p_menu", false) | ("p_dock", false) | ("p_float", false) => {
                if !self.get("p_menu") && !self.get("p_dock") && !self.get("p_float") {
                    self.values.insert("p_float".into(), true);
                }
            }
            _ => {}
        }
    }

    pub fn commit(&self, store: &SettingsStore) {
        for (k, v) in &self.values {
            store.write_bool(k, *v);
        }
        store.write("iv", &self.interval.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("aib-settings-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn presence_failsafe_and_legacy_migration() {
        let dir = temp_dir("presence");
        let store = SettingsStore::new(dir.clone());
        assert!(store.first_run_needed());
        assert_eq!(
            Presence::load(&store),
            Presence {
                menubar: false,
                dock: true,
                float: true
            }
        );

        store.write("p_menu", "0");
        store.write("p_dock", "0");
        store.write("p_float", "0");
        assert!(!store.first_run_needed());
        assert_eq!(
            Presence::load(&store),
            Presence {
                menubar: false,
                dock: false,
                float: true
            }
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn draft_bidirectional_parent_child_cascade() {
        let dir = temp_dir("cascade");
        let store = SettingsStore::new(dir.clone());
        let mut draft = DraftSettings::from_store(&store, false);

        draft.toggle_key("claude_on");
        assert!(!draft.get("claude_on"));
        assert!(!draft.get("c5"));
        assert!(!draft.get("c7"));

        draft.toggle_key("c5");
        assert!(draft.get("claude_on"));
        assert!(draft.get("c5"));
        assert!(!draft.get("c7"));

        draft.toggle_key("c5");
        assert!(!draft.get("claude_on"));

        // Turning off all placements forces p_float back on
        draft.toggle_key("p_dock");
        draft.toggle_key("p_float");
        assert!(draft.get("p_float"));

        draft.commit(&store);
        assert!(!store.read_bool("claude_on", true));
        assert!(store.read_bool("p_float", false));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_bypass_for_update_keys() {
        let dir = temp_dir("cache");
        let store = SettingsStore::new(dir.clone());
        store.write("latest_release", "v0.11.0");
        fs::write(dir.join("latest_release"), "v0.12.0\r\n").unwrap();
        assert_eq!(store.read("latest_release", ""), "v0.12.0");
        let _ = fs::remove_dir_all(&dir);
    }
}
