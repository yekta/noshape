//! Every token by its key, with what it is and does: the tokens list themselves, so nothing can be left out
//! (docs/THEMES.md is written from this).

use crate::parse::Token;
use crate::Theme;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Color,
    Number,
    Text,
    /// Font families.
    Names,
    Shadow,
    Choice(&'static [&'static str]),
    /// A section of the keys that follow.
    Group,
    /// Taken from other tokens by itself: nothing to set.
    Follows,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub key: String,
    pub kind: Kind,
    /// Empty when neither the token's own words nor its name say it.
    pub says: String,
}

impl Listed {
    pub(crate) fn group(key: &str, says: &str, about: &str) -> Listed {
        Listed { key: key.into(), kind: Kind::Group, says: together(says, about) }
    }

    pub(crate) fn token(key: &str, says: &str, about: &str, kind: Kind) -> Listed {
        let own = together(says, about);
        Listed { key: key.into(), kind, says: if own.is_empty() { by_name(key, kind).unwrap_or_default() } else { own } }
    }

    pub(crate) fn follows(key: &str) -> Listed {
        Listed { key: key.into(), kind: Kind::Follows, says: String::new() }
    }
}

/// Every key of a theme file, in the files' order.
pub fn listed() -> Vec<Listed> {
    let mut all = Vec::new();
    Theme::list("", "", &mut all);
    all
}

fn together(says: &str, about: &str) -> String {
    [says, about].map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

/// What the end of a name says: of a colour, and of a number.
const ENDS: [(&str, &str, &str); 48] = [
    ("fill", "Background", ""),
    ("ink", "Text and icons", ""),
    ("text", "Text", "Text size"),
    ("line", "Outline or dividing line", "Line width"),
    ("outline", "Outline", "Outline width"),
    ("border", "Outline", "Outline width"),
    ("edge", "Edge", "Edge width"),
    ("rim", "Rim", "Rim width"),
    ("ring", "Ring", "Ring width"),
    ("mark", "Sign in it", "Sign size"),
    ("arrow", "Arrow", "Arrow size"),
    ("icon", "Icon", "Icon size"),
    ("track", "Track", "Track height"),
    ("thumb", "Raised part", ""),
    ("knob", "Knob", "Knob size"),
    ("hover", "While the pointer is on it", ""),
    ("hovered", "While the pointer is on it", ""),
    ("pressed", "While pressed", ""),
    ("selected", "While selected", ""),
    ("picked", "While picked", ""),
    ("active", "While in use", ""),
    ("focus", "With the keyboard's focus", ""),
    ("on", "While switched on or shown", ""),
    ("off", "While it can't be used", ""),
    ("idle", "At rest", ""),
    ("rest", "At rest", ""),
    ("quiet", "Kept quiet", ""),
    ("height", "", "Height"),
    ("width", "", "Width"),
    ("size", "", "Size"),
    ("radius", "", "Corner radius"),
    ("corner", "", "Corner radius"),
    ("gap", "", "Room between its parts"),
    ("left", "", "Room at the left"),
    ("right", "", "Room at the right"),
    ("top", "", "Room above"),
    ("bottom", "", "Room below"),
    ("side", "", "Room at the sides"),
    ("pad", "", "Room around it"),
    ("padding", "", "Room around it"),
    ("inset", "", "Room between its edge and what is in it"),
    ("margin", "", "Room around it"),
    ("weight", "", "Font weight"),
    ("row", "Row", "Row height"),
    ("opacity", "", "Opacity"),
    ("shadow", "", ""),
    ("x", "", "Room at the sides"),
    ("y", "", "Room above and below"),
];

/// What a name says by itself: `picks_fill` is "Picks: background".
fn by_name(key: &str, kind: Kind) -> Option<String> {
    let name = key.rsplit('.').next()?;
    let mut parts: Vec<&str> = name.split('-').collect();
    let mut said = Vec::new();
    while let Some(end) = parts.last().and_then(|p| ENDS.iter().find(|e| e.0 == *p)) {
        let words = match kind {
            Kind::Color => end.1,
            Kind::Number => end.2,
            Kind::Shadow => "Shadow",
            _ => "",
        };
        // Of a colour's name every part can say something; a number's end alone does.
        if words.is_empty() || (kind != Kind::Color && !said.is_empty()) {
            break;
        }
        said.push(words);
        parts.pop();
    }
    if said.is_empty() {
        return None;
    }
    said.reverse();
    let what = said.iter().enumerate().map(|(i, s)| if i == 0 { (*s).to_string() } else { s.to_lowercase() }).collect::<Vec<_>>().join(", ");
    Some(if parts.is_empty() {
        format!("{what}.")
    } else {
        let mut thing = parts.join(" ");
        thing[..1].make_ascii_uppercase();
        format!("{thing}: {}.", what.to_lowercase())
    })
}
