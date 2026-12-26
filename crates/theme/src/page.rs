//! docs/THEMES.md, written from the tokens.

use crate::parse::written;
use crate::{EXAMPLE, Kind, listed};
use std::fmt::Write as _;

const HEAD: &str = "<!-- Written from crates/theme by `UPDATE_DOCS=1 cargo test -p noshape-theme`: don't edit by hand. -->

# Themes of your own

Preferences > Theming chooses the look: New, Classic, or a theme of your own. A theme is a text file ending in `.toml` in the folder
`themes` of Noshape's settings folder; \"Open the themes folder\" on that page shows it. It appears in the list by its `name`.

- `extends = \"light\"` or `extends = \"dark\"` says which look it changes. Name only what you change; the rest stays, and follows: what
  refers to a colour you changed changes with it. A theme may also extend another file in the folder, by its name without `.toml`.
- Saving the file changes the open app at once. A mistake is reported with its line and key, and the last good look stays.
- **Colours** are `\"#rrggbb\"`, or another key's name (`\"accent.fill\"`, `\"grey.200\"` of the palette), with an opacity after a slash:
  `\"accent.fill / 40%\"`.
- **Numbers** are points (at 200 % two pixels each), or a sum of keys and numbers: `\"radius.md + 4\"`. They can't be negative; text is 6 to 64,
  a weight 100 to 900, an opacity 0 to 1.
- **Shadows** are lists of layers: `[{ y = 1, blur = 2, color = \"black / 8%\" }]`, each with `x`, `y`, `blur`, `spread` and `color`. `[]` is none.
- **Fonts** are lists of families, `[\"Inter\"]`: the first counts, and must be installed.
- Pick distances, hover delays and where a drag starts are behaviour, not look: no theme changes them.

An example:

";

pub fn page() -> String {
    let (light, dark) = (written("light"), written("dark"));
    let mut page = format!("{HEAD}```toml\n{}```\n\n## Palette\n\nThe colours the other keys refer to. Change one here and everything drawn with it follows; you can add names of your own.\n\n| Key | Light | Dark |\n|---|---|---|\n", EXAMPLE.1);
    let value = |all: &std::collections::BTreeMap<String, String>, key: &str| all.get(key).map_or(String::new(), |v| if v.is_empty() { "`[]`".into() } else { format!("`{v}`") });
    let in_dark = |key: &str| if light.get(key) == dark.get(key) { String::new() } else { value(&dark, key) };
    for key in dark.keys().filter(|k| k.starts_with("palette.")) {
        let _ = writeln!(page, "| `{key}` | {} | {} |", value(&light, key), in_dark(key));
    }
    page += "\n## Every key\n\nDark is empty where it is as in Light.\n";
    let mut open = None;
    for token in listed() {
        match token.kind {
            Kind::Follows => {}
            Kind::Group => open = None,
            _ => {
                let section = token.key.rsplit_once('.').map_or("", |(section, _)| section);
                if open.as_deref() != Some(section) {
                    let about = listed().into_iter().find(|l| l.kind == Kind::Group && l.key == section).map_or(String::new(), |l| l.says);
                    let _ = write!(page, "\n### {}\n\n{}| Key | What it does | Light | Dark |\n|---|---|---|---|\n", if section.is_empty() { "The theme" } else { section }, if about.is_empty() { String::new() } else { format!("{about}\n\n") });
                    open = Some(section.to_string());
                }
                let choices = if let Kind::Choice(names) = token.kind { format!(" One of {}.", names.iter().map(|n| format!("`\"{n}\"`")).collect::<Vec<_>>().join(", ")) } else { String::new() };
                let _ = writeln!(page, "| `{}` | {}{choices} | {} | {} |", token.key, token.says, value(&light, &token.key), in_dark(&token.key));
            }
        }
    }
    page + "\n`[bridge]` and `[bridge-hex]` in the shipped files give the last older screens their colours. They follow the keys above by themselves: leave them out.\n"
}
