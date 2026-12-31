//! Preferences › Theming as saved in `preferences.json`: which look the app shows, and light or dark.

use noshape_theme::{Own, own, own_themes};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Look {
    Classic,
    New,
    /// A theme of the user's own: its file's name in [`themes_folder`].
    Own(String),
}

/// The look until the user picks one.
impl Default for Look {
    fn default() -> Look {
        if noshape_theme::NEW_BY_DEFAULT { Look::New } else { Look::Classic }
    }
}

impl From<String> for Look {
    fn from(saved: String) -> Look {
        match saved.as_str() {
            "classic" => Look::Classic,
            "new" => Look::New,
            file if file.ends_with(".toml") => Look::Own(saved),
            _ => Look::default(),
        }
    }
}

impl From<Look> for String {
    fn from(look: Look) -> String {
        match look {
            Look::Classic => "classic".into(),
            Look::New => "new".into(),
            Look::Own(file) => file,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Shade {
    #[default]
    Light,
    Dark,
    /// As the computer is set.
    System,
}

impl Shade {
    pub const ALL: [(&'static str, Shade); 3] = [("light", Shade::Light), ("dark", Shade::Dark), ("system", Shade::System)];

    pub fn name(self) -> &'static str {
        Shade::ALL[self as usize].0
    }

    /// `system_dark`: whether the computer shows dark.
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Shade::Light => false,
            Shade::Dark => true,
            Shade::System => system_dark,
        }
    }
}

impl From<String> for Shade {
    fn from(saved: String) -> Shade {
        Shade::ALL.iter().find(|(name, _)| *name == saved).map_or_else(Shade::default, |(_, shade)| *shade)
    }
}

impl From<Shade> for String {
    fn from(shade: Shade) -> String {
        shade.name().into()
    }
}

/// What the two settings say together. `mode` is absent in a file from before it, whose `darkMode` then counts.
pub fn shade(mode: Option<Shade>, dark_mode: bool) -> Shade {
    mode.unwrap_or(if dark_mode { Shade::Dark } else { Shade::Light })
}

/// `NOSHAPE_THEME=light|dark|classic` decides the look whatever is saved: which one, and whether it is dark.
pub fn asked_by_env() -> Option<(Look, bool)> {
    match std::env::var("NOSHAPE_THEME").ok()?.as_str() {
        "light" => Some((Look::New, false)),
        "dark" => Some((Look::New, true)),
        "classic" => Some((Look::Classic, false)),
        _ => None,
    }
}

/// Where the user's own themes are.
pub fn themes_folder() -> PathBuf {
    crate::config_dir().join("themes")
}

pub fn own_look(file: &str) -> Option<Own> {
    own(&themes_folder(), file)
}

pub fn own_looks() -> Vec<Own> {
    own_themes(&themes_folder())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_look_reads_back_and_an_unknown_one_is_the_default() {
        for (saved, look) in [("classic", Look::Classic), ("new", Look::New), ("mine.toml", Look::Own("mine.toml".into())), ("newer", Look::default())] {
            assert_eq!(Look::from(saved.to_string()), look);
        }
        assert_eq!(String::from(Look::Own("mine.toml".into())), "mine.toml");
        assert_eq!(serde_json::to_string(&Look::New).unwrap(), "\"new\"");
    }

    #[test]
    fn a_file_from_before_keeps_its_dark_mode() {
        assert_eq!((shade(None, true), shade(None, false), shade(Some(Shade::Light), true)), (Shade::Dark, Shade::Light, Shade::Light));
        assert!(Shade::System.is_dark(true) && !Shade::System.is_dark(false) && Shade::Dark.is_dark(false));
        for (name, shade) in Shade::ALL {
            assert_eq!((shade.name(), serde_json::to_value(shade).unwrap()), (name, name.into()));
        }
    }
}
