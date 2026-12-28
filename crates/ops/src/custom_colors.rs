//! The Appearance dialog's Custom colors: the user's, not a document's (live2 hm1228-custcolor2: listed for another part
//! and in another document), kept in the config dir in the order they were added.

use std::sync::RwLock;
use std::time::SystemTime;

type Rgb = [u8; 3];

type Cached = (Option<SystemTime>, Vec<Rgb>);

static CACHE: RwLock<Option<Cached>> = RwLock::new(None);

fn path() -> std::path::PathBuf {
    noshape_scene::config_dir().join("custom-colors.json")
}

fn saved_at() -> Option<SystemTime> {
    std::fs::metadata(path()).and_then(|m| m.modified()).ok()
}

/// The saved colours, read again only when the file was written since (the app and the agent API share it).
pub fn current() -> Vec<Rgb> {
    let at = saved_at();
    if let Some((of, colors)) = &*CACHE.read().unwrap_or_else(|e| e.into_inner()) && *of == at {
        return colors.clone();
    }
    let colors: Vec<Rgb> = std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = Some((at, colors.clone()));
    colors
}

/// `color` at the end, also when it is already there (live).
pub fn add(color: Rgb) {
    let mut colors = current();
    colors.push(color);
    save(colors);
}

pub fn update(index: usize, color: Rgb) {
    let mut colors = current();
    let Some(kept) = colors.get_mut(index) else { return };
    *kept = color;
    save(colors);
}

pub fn remove(index: usize) {
    let mut colors = current();
    if index >= colors.len() {
        return;
    }
    colors.remove(index);
    save(colors);
}

fn save(colors: Vec<Rgb>) {
    if let Ok(text) = serde_json::to_string(&colors) {
        let _ = std::fs::create_dir_all(noshape_scene::config_dir());
        let _ = std::fs::write(path(), text);
    }
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = Some((saved_at(), colors));
}
