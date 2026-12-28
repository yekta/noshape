//! The Appearance dialog's Custom colors: the user's, not a document's (live2 hm1228-custcolor2: listed for another part
//! and in another document), kept in the config dir in the order they were added.

type Rgb = [u8; 3];

static CACHE: parking_lot::RwLock<Option<Vec<Rgb>>> = parking_lot::RwLock::new(None);

fn path() -> std::path::PathBuf {
    crate::paths::config_dir().join("custom-colors.json")
}

/// The saved colours (read once, then cached).
pub fn current() -> Vec<Rgb> {
    if let Some(colors) = &*CACHE.read() {
        return colors.clone();
    }
    let colors: Vec<Rgb> = std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    *CACHE.write() = Some(colors.clone());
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
        let _ = std::fs::create_dir_all(crate::paths::config_dir());
        let _ = std::fs::write(path(), text);
    }
    *CACHE.write() = Some(colors);
}
