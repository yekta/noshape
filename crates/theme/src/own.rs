//! Theme files of the user's own: `<config>/themes/*.toml`, each naming only what it changes of Light or Dark
//! (docs/THEMES.md).

use std::path::Path;

use crate::parse::{Problem, ThemeError, parse_own};
use crate::{Theme, shipped_source};

/// A file to start from and two finished themes, put into a themes folder that is still empty.
pub const EXAMPLES: [(&str, &str); 3] = [
    ("my-theme.toml", include_str!("../themes/example.toml")),
    ("sand.toml", include_str!("../themes/sand.toml")),
    ("midnight.toml", include_str!("../themes/midnight.toml")),
];

const MOST_BYTES: u64 = 1 << 20;

pub struct Own {
    /// The file's name, which a saved choice keeps ("my-theme.toml").
    pub id: String,
    /// What it calls itself, else its file's name without the ending.
    pub name: String,
    pub theme: Result<Theme, ThemeError>,
}

/// The theme of the file `id` in `folder`. None when there is no such file.
pub fn own(folder: &Path, id: &str) -> Option<Own> {
    let source = source(folder, id)?;
    let theme = source.and_then(|source| {
        // A theme of one's own may extend another one there, but never stands in for a shipped one.
        let find = |name: &str| {
            let name = name.trim_end_matches(".toml");
            shipped_source(name).or_else(|| self::source(folder, &format!("{name}.toml"))?.ok())
        };
        parse_own(id, &source, &find)
    });
    let name = theme.as_ref().map_or_else(|_| id.trim_end_matches(".toml").to_string(), |t| t.name.clone());
    Some(Own { id: id.into(), name, theme })
}

/// Every theme in `folder`, by name.
pub fn own_themes(folder: &Path) -> Vec<Own> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Vec<Own> = files.filter_map(|f| f.file_name().into_string().ok()).filter(|id| !id.starts_with('.')).filter_map(|id| own(folder, &id)).collect();
    all.sort_by_cached_key(|t| (t.name.to_lowercase(), t.id.clone()));
    all
}

fn source(folder: &Path, id: &str) -> Option<Result<String, ThemeError>> {
    if !id.ends_with(".toml") || Path::new(id).file_name().is_none_or(|name| name != id) {
        return None;
    }
    let path = folder.join(id);
    let size = std::fs::metadata(&path).ok().filter(|m| m.is_file())?.len();
    let fault = |message: String| Err(ThemeError { problems: vec![Problem { file: id.into(), line: 0, key: String::new(), message }] });
    if size > MOST_BYTES {
        return Some(fault("is larger than 1 MB".into()));
    }
    Some(match std::fs::read(&path).map(String::from_utf8) {
        Ok(Ok(text)) => Ok(text),
        Ok(Err(_)) => fault("isn't plain text (UTF-8)".into()),
        Err(e) => fault(format!("can't be read: {e}")),
    })
}
