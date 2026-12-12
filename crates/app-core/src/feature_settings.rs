//! Onshape's remembered feature settings (live 1987): a feature dialog's parameters marked REMEMBER_PREVIOUS_VALUE
//! are saved on ✓ (never ✕), per user and per feature type, and a new feature of that type opens with them in any
//! document. Values without units carry everywhere; lengths and angles are kept per the document's length / angle
//! unit. Kept in `feature_settings.json` in the config directory, read once and written off the UI thread; only the
//! app keeps them across sessions ([`enable`]), so tests stay independent.

use noshape_model::params::ParamValue;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// A feature type's remembered values: group ("" unitless, "length:<unit>", "angle:<unit>") → parameter → value.
pub type Groups = BTreeMap<String, BTreeMap<String, ParamValue>>;

static PERSIST: AtomicBool = AtomicBool::new(false);
static STORE: Mutex<Option<BTreeMap<String, Groups>>> = Mutex::new(None);

/// The app keeps them across sessions (called once at startup).
pub fn enable() {
    PERSIST.store(true, Ordering::Relaxed);
}

fn path() -> std::path::PathBuf {
    crate::paths::config_dir().join("feature_settings.json")
}

/// The values a session finds on disk (none when the file is missing or unreadable).
fn read(path: &std::path::Path) -> BTreeMap<String, Groups> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn with_store<R>(f: impl FnOnce(&mut BTreeMap<String, Groups>) -> R) -> R {
    let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let store = g.get_or_insert_with(|| read(&path()));
    f(store)
}

/// What the user last committed in feature type `key` (empty in tests or before any commit).
pub fn get(key: &str) -> Groups {
    if !PERSIST.load(Ordering::Relaxed) {
        return Groups::new();
    }
    with_store(|s| s.get(key).cloned().unwrap_or_default())
}

/// A commit's values replace the same values of `key` (the rest stay: other units' lists, a parameter not remembered
/// this time) and are written to disk.
pub fn put(key: &str, groups: &Groups) {
    if !PERSIST.load(Ordering::Relaxed) {
        return;
    }
    let bytes = with_store(|s| {
        let entry = s.entry(key.to_string()).or_default();
        for (g, values) in groups {
            entry.entry(g.clone()).or_default().extend(values.clone());
        }
        serde_json::to_vec_pretty(s).unwrap_or_default()
    });
    let p = path();
    std::thread::spawn(move || {
        let _ = std::fs::write(p, bytes);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live2 ev1212 batch 22: a ✓'d Boolean's Keep tools is there in the next session (written as `put` writes it, read
    /// as a starting app reads it).
    #[test]
    fn a_committed_keep_tools_is_read_back_by_the_next_session() {
        let groups: Groups = [(String::new(), [("keepTools".to_string(), ParamValue::Bool(true))].into_iter().collect())].into_iter().collect();
        let store: BTreeMap<String, Groups> = [("booleanBodies".to_string(), groups)].into_iter().collect();
        let file = std::env::temp_dir().join(format!("noshape-feature-settings-{}.json", std::process::id()));
        std::fs::write(&file, serde_json::to_vec_pretty(&store).unwrap()).unwrap();
        let back = read(&file);
        let _ = std::fs::remove_file(&file);
        assert_eq!(back.get("booleanBodies").and_then(|g| g.get("")).and_then(|v| v.get("keepTools")), Some(&ParamValue::Bool(true)));
    }
}
