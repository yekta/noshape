//! docs/THEMES.md, written from the tokens.

use crate::parse::written;
use crate::{EXAMPLES, Kind, Listed, listed};
use std::fmt::Write as _;

const HEAD: &str = "<!-- Written from crates/theme by `UPDATE_DOCS=1 cargo test -p noshape-theme`: don't edit by hand. -->

# Themes of your own

A theme is a text file that says which colours, corners, sizes, fonts and shadows Noshape draws with. Two finished ones, *Sand* and
*Midnight*, stand below to start from.

## Make one

1. In Preferences > Theming click \"Open the folder for your own themes\". While the folder is empty, Noshape puts three files there:
   `my-theme.toml`, a short one to fill in, and the finished `sand.toml` and `midnight.toml`.
2. Copy one, or change it in place, with any text editor. The file's name must end in `.toml`; the list shows its `name`.
3. Choose it in the same page's list and press \"Save theme\". Every open window shows it at once.
4. Go on editing: each time you save the file, the open app changes with it.

The smallest theme is three lines:

```toml
extends = \"dark\"
[accent]
fill = \"#e0a03a\"
```

## What to change first

- **One colour**: `accent.fill` is the colour of what is on or chosen; `accent.soft`, `accent.outline` and `accent.text` are its light
  ground, its line and its text. `state.selected`, `border.focus`, `text.link` and `icon.accent` have the same blue from the palette:
  name them too, as Sand does.
- **The whole mood**: the greys of the palette. Panels, lines, texts and icons all refer to them, so eleven lines change every screen.
- **Corners**: the five steps `radius.xs` to `radius.xl`. A menu around rounded items gets their corner and the room around them.
  No item is rounder than `radius.md`, however high it is.
- **Text**: `font.ui`, `font.mono` and the steps of `font.size`.
- **How roomy it is**: `size.md` is every button, field, menu item and row, `size.sm` the small ones; `space` is the room between them.
- **The 3D view**: `view3d.background`, `view3d.highlight` (hovered and selected), `view3d.sketch`, `view3d.plane`, `view3d.light`.
  A sketch colour someone picked in \"Graphics preferences\" wins over the theme's.
- **One screen only**: the sections further down, such as `menu`, `form` (the dialogs of features), `modal` (the other dialogs),
  `shell` (toolbar, tabs, side bars), `start` (the Documents page), `typing` (text fields, the code editor,
  scroll bars) or `dimension`. Name these last: they refer to the keys above and follow them.

## How values are written

- `extends = \"light\"` or `extends = \"dark\"` says which look it changes. Name only what you change; the rest stays, and follows: what
  refers to a colour you changed changes with it. A theme may also extend another file in the folder, by its name without `.toml`.
- **Colours** are `\"#rrggbb\"`, or another key's name (`\"accent.fill\"`, `\"grey.200\"` of the palette), with an opacity after a slash:
  `\"accent.fill / 40%\"`.
- **Numbers** are points (at 200 % two pixels each), or a sum of keys and numbers: `\"radius.md + 4\"`. They can't be negative; text is 6 to 64,
  a weight 100 to 900, an opacity 0 to 1.
- **Shadows** are lists of layers: `[{ y = 1, blur = 2, color = \"black / 8%\" }]`, each with `x`, `y`, `blur`, `spread` and `color`. `[]` is none.
- **Fonts** are lists of families, `[\"Inter\"]`: the first one that is installed counts.
- A key is written with its section in front, `accent.fill = \"#2f7d6b\"` at the top of the file, or under a line `[accent]` without it.
- Pick distances, hover delays and where a drag starts are behaviour, not look: no theme changes them.

## When something is wrong

- A mistake never closes the app: the last good look stays, and the page and the bell say which file, line and key, as in
  `my-theme.toml:7: text.primary: there is no \"blu\" to refer to`.
- A key that doesn't exist is a mistake as well, with the nearest one there is as a guess.
- Text should stand out from its ground at least 4.5 to 1, icons and lines that say something 3 to 1. Sand and Midnight keep to that;
  Noshape doesn't stop a theme that doesn't.
- `NOSHAPE_THEME`, when it is set, wins over the choice in Preferences.
- Agents choose a theme with the op `ui_preferences` and `{\"look\": \"sand.toml\"}`; its reply lists the themes and what is wrong with them.

";

pub fn page() -> String {
    let (light, dark) = (written("light"), written("dark"));
    let mut page = HEAD.to_string();
    for ((file, text), title) in EXAMPLES.iter().zip(["## A file to start from", "## Sand, a finished light theme", "## Midnight, a finished dark theme"]) {
        let _ = write!(page, "{title}\n\n`{file}`:\n\n```toml\n{text}```\n\n");
    }
    page += "## Palette\n\nThe colours the other keys refer to. Change one here and everything drawn with it follows; you can add names of your own.\n\n| Key | Light | Dark |\n|---|---|---|\n";
    let value = |all: &std::collections::BTreeMap<String, String>, key: &str| all.get(key).map_or(String::new(), |v| if v.is_empty() { "`[]`".into() } else { format!("`{v}`") });
    let in_dark = |key: &str| if light.get(key) == dark.get(key) { String::new() } else { value(&dark, key) };
    for key in dark.keys().filter(|k| k.starts_with("palette.")) {
        let _ = writeln!(page, "| `{key}` | {} | {} |", value(&light, key), in_dark(key));
    }
    page += "\n## Every key\n\nDark is empty where it is as in Light.\n";
    let all = listed();
    let section = |token: &Listed| token.key.rsplit_once('.').map_or(String::new(), |(section, _)| section.to_string());
    let mut sections: Vec<String> = Vec::new();
    for token in all.iter().filter(|t| !matches!(t.kind, Kind::Follows | Kind::Group)) {
        if !sections.contains(&section(token)) {
            sections.push(section(token));
        }
    }
    for name in sections {
        let _ = write!(page, "\n### {}\n\n", if name.is_empty() { "The theme" } else { &name });
        if let Some(about) = all.iter().find(|l| l.kind == Kind::Group && l.key == name && !l.says.is_empty()) {
            let _ = write!(page, "{}\n\n", about.says);
        }
        page += "| Key | What it does | Light | Dark |\n|---|---|---|---|\n";
        for token in all.iter().filter(|t| !matches!(t.kind, Kind::Follows | Kind::Group) && section(t) == name) {
            let choices = if let Kind::Choice(names) = token.kind { format!(" One of {}.", names.iter().map(|n| format!("`\"{n}\"`")).collect::<Vec<_>>().join(", ")) } else { String::new() };
            let _ = writeln!(page, "| `{}` | {}{choices} | {} | {} |", token.key, token.says, value(&light, &token.key), in_dark(&token.key));
        }
    }
    page + "\n`[bridge]` and `[bridge-hex]` in the shipped files give the last older screens their colours. They follow the keys above by themselves: leave them out.\n"
}
