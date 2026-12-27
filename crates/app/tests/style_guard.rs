//! Looks come from the theme: colours, sizes, radii, shadows, opacities and fonts typed into the UI crates may only
//! become fewer (docs/DESIGN.md). style_guard.txt holds each crate's counts; a migrated crate is at zero and stays there.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Counts = BTreeMap<String, usize>;

const KINDS: [(&str, &str); 10] = [
    ("ring", "noshape_ui::focus_ring, or cell_frame in a table"),
    ("colour", "a role of the theme, e.g. noshape_theme::current().text.muted, or theme::p() on a screen that still has the old look"),
    ("size", "noshape_theme::current().size, .space or .font.size"),
    ("height", "a component of noshape_ui, or a step: noshape_theme::current().size.sm.height"),
    ("radius", "noshape_theme::current().radius"),
    ("shadow", "noshape_theme::current().shadow"),
    ("opacity", "noshape_theme::current().opacity, or a role that already has the right strength"),
    ("font", "noshape_theme::current().font"),
    ("dead-space", ".joined() beside the gap, or a group of noshape_ui: no room between two things to click may be dead"),
    ("animation", "nothing, for a state: hover, pressed, selected, focused and disabled switch at once. Only what opens, closes or moves may take noshape_theme::current().motion"),
];

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// What a line of code types in, by kind.
/// `: px(n)` with an `n` that isn't 0.
fn spread(after: &str) -> bool {
    let number = after.trim_start_matches(':').trim_start().strip_prefix("px(").and_then(|n| n.split(')').next());
    number.and_then(|n| n.parse::<f32>().ok()).is_some_and(|n| n != 0.)
}

/// A height an item could have (docs/DESIGN.md "Items come in five sizes"); smaller ones are marks, larger ones content.
fn item_height(argument: &str) -> bool {
    let number = argument.strip_prefix("px(").and_then(|a| a.split(')').next()).and_then(|n| n.parse::<f32>().ok());
    number.is_some_and(|n| (18. ..=56.).contains(&n))
}

fn typed_in(line: &str, mut found: impl FnMut(&'static str)) {
    let code = line.find("//").filter(|at| !line[..*at].ends_with(':')).map_or(line, |at| &line[..at]);
    let bytes = code.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if !is_word(bytes[at]) {
            at += 1;
            continue;
        }
        let start = at;
        while at < bytes.len() && is_word(bytes[at]) {
            at += 1;
        }
        let word = &code[start..at];
        let method = code[..start].ends_with('.');
        let path = code[..start].ends_with("FontWeight::");
        let argument = code[at..].strip_prefix('(').map(str::trim_start);
        let number = argument.is_some_and(|a| a.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()));
        let zero = argument.is_some_and(|a| a.split(')').next().is_some_and(|n| n.parse() == Ok(0.0)));
        let nothing = argument.is_some_and(|a| a.starts_with(')'));
        let hex = word.strip_prefix("0x").is_some_and(|d| matches!(d.len(), 6 | 8) && d.bytes().all(|b| b.is_ascii_hexdigit()));
        match word {
            _ if hex => found("colour"),
            "hsla" | "hsl" if number => found("colour"),
            "white" | "black" if nothing && !method => found("colour"),
            "px" | "rems" if number && !zero => found("size"),
            "h" | "min_h" | "size" if method && argument.is_some_and(item_height) => found("height"),
            "border_2" if method && nothing => found("ring"),
            "spread_radius" if spread(&code[at..]) => found("ring"),
            "BoxShadow" if code[at..].trim_start().starts_with('{') => found("shadow"),
            "opacity" if method && number && !zero && !argument.is_some_and(|a| a.starts_with("1.)")) => found("opacity"),
            "font_family" if argument.is_some_and(|a| a.starts_with('"')) => found("font"),
            "font_bold" | "font_semibold" | "font_medium" if method => found("font"),
            _ if path => found("font"),
            _ if method && word.starts_with("rounded_") && nothing && word != "rounded_none" => found("radius"),
            _ if method && word.starts_with("rounded") && argument.and_then(|a| a.strip_prefix("px(")).is_some_and(|a| a.starts_with(|c: char| c.is_ascii_digit())) => found("radius"),
            _ if method && word.starts_with("shadow_") && nothing && word != "shadow_none" => found("shadow"),
            _ => {}
        }
    }
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Whether the element whose builder has the plain gap `lines[at]` holds two or more things to click: read off the
/// indentation, so what a function called there builds isn't seen.
fn dead_space(lines: &[&str], at: usize) -> bool {
    let line = lines[at];
    if !line.contains(".gap(px(") && !line.contains(".gap(noshape_ui::room(") && !line.contains(".gap(noshape_ui::spaced(") && !line.contains(".gap_") || line.contains(".joined()") || line.trim_start().starts_with("let ") {
        return false;
    }
    let depth = indent(line);
    if lines[..at].iter().rev().take_while(|l| indent(l) >= depth).any(|l| indent(l) == depth && l.contains(".joined()")) {
        return false;
    }
    let rest = lines[at + 1..].iter().take_while(|l| l.trim().is_empty() || indent(l) >= depth);
    let mut clicks = 0;
    for l in rest {
        if indent(l) == depth && l.contains(".joined()") {
            return false;
        }
        clicks += usize::from(l.contains(".on_click(") || l.contains(".on_mouse_down("));
    }
    clicks > 1
}

/// Whether `line` starts an animation, whatever it moves: a new one has to be allowed by hand.
fn animated(line: &str) -> bool {
    [".with_animation(", ".with_animations(", "transition(", "transition_with_status(", "spring(", "animate_keyframes("].iter().any(|call| {
        line.split("//").next().unwrap_or_default().match_indices(call).any(|(at, _)| call.starts_with('.') || !line[..at].ends_with(|c: char| c == '_' || c == '.' || c.is_alphanumeric()))
    })
}

/// The counts of one source file, without its test modules.
fn count(source: &str, counts: &mut Counts) {
    let all: Vec<&str> = source.lines().collect();
    let mut lines = all.iter().copied().enumerate();
    while let Some((at, line)) = lines.next() {
        if line.trim() == "#[cfg(test)]" {
            let Some((_, item)) = lines.by_ref().find(|(_, l)| !l.trim_start().starts_with("#[")) else { return };
            if item.trim_end().ends_with('{') {
                let end = format!("{}}}", &item[..item.len() - item.trim_start().len()]);
                lines.by_ref().find(|(_, l)| l.trim_end() == end);
            }
            continue;
        }
        typed_in(line, |kind| *counts.entry(kind.into()).or_default() += 1);
        if animated(line) {
            *counts.entry("animation".into()).or_default() += 1;
        }
        if dead_space(&all, at) {
            *counts.entry("dead-space".into()).or_default() += 1;
        }
    }
}

/// Tests, and the scenes a speed run measures: no user sees them.
pub(super) fn is_test_file(path: &Path) -> bool {
    path.components().any(|part| {
        let part = part.as_os_str().to_string_lossy();
        part.trim_end_matches(".rs").split('_').any(|word| matches!(word, "test" | "tests" | "bench"))
    })
}

pub(super) fn sources(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// Files that hold the new look's values until the theme files take them.
const THEME_TABLES: [&str; 1] = ["view_look.rs"];

/// Data, not a look: colours the user picks from or a result is painted with, the same in every theme (file, constant).
const PICKED_COLOURS: [(&str, &str); 12] = [
    ("graphics_prefs_dialog.rs", "PICKER"),
    ("drawing_note_color.rs", "STANDARD"),
    ("drawing_note_color.rs", "GRID"),
    ("appearance.rs", "PALETTE_TOP_A"),
    ("appearance.rs", "PALETTE_TOP_B"),
    ("appearance.rs", "PALETTE_GREYS"),
    ("appearance.rs", "PALETTE_GRID"),
    ("thickness.rs", "PALETTES"),
    ("thickness.rs", "CURVATURE_PALETTES"),
    ("thickness.rs", "BELOW"),
    ("thickness.rs", "ABOVE"),
    ("thickness.rs", "DIMMED"),
];

/// Data as well: the pictures of the surroundings a part can mirror, computed from their colours.
const PICTURES: [&str; 1] = ["environment_maps.rs"];

/// `source` without the constant `name`, whose lines become empty; `None` when it isn't there.
fn without(source: &str, name: &str) -> Option<String> {
    let mut lines: Vec<&str> = source.lines().collect();
    let start = lines.iter().position(|l| l.trim_start_matches("pub ").starts_with(&format!("const {name}:")))?;
    let end = start + lines[start..].iter().position(|l| l.trim_end().ends_with(';'))?;
    lines[start..=end].fill("");
    Some(lines.join("\n"))
}

fn looks(file: &Path) -> String {
    let mut source = std::fs::read_to_string(file).unwrap();
    for (_, name) in PICKED_COLOURS.iter().filter(|(at, _)| file.ends_with(at)) {
        source = without(&source, name).unwrap_or_else(|| panic!("{} has no constant {name} any more: take it out of PICKED_COLOURS", file.display()));
    }
    source
}

fn today() -> BTreeMap<String, Counts> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(crates).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !matches!(name.as_str(), "app" | "app-core" | "scene") && !name.ends_with("-ui") {
            continue;
        }
        let src = entry.path().join("src");
        let mut files = Vec::new();
        sources(&src, &mut files);
        files.retain(|file| !is_test_file(file.strip_prefix(&src).unwrap()));
        files.retain(|file| !THEME_TABLES.iter().chain(&PICTURES).any(|table| file.ends_with(table)));
        let counts: &mut Counts = all.entry(name).or_default();
        for file in files {
            count(&looks(&file), counts);
        }
    }
    all
}

#[test]
fn typed_in_looks_only_become_fewer() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/style_guard.txt");
    let mut allowed: BTreeMap<(String, String), usize> = BTreeMap::new();
    for line in std::fs::read_to_string(&file).unwrap().lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.split_whitespace();
        let (Some(name), Some(kind), Some(n)) = (parts.next(), parts.next(), parts.next()) else { continue };
        allowed.insert((name.into(), kind.into()), n.parse().unwrap());
    }
    let lower = std::env::var_os("LOWER_STYLE_GUARD").is_some();
    let mut over = Vec::new();
    let mut table = String::from("# Looks typed into the code instead of taken from the theme, per crate. These only go down:\n# LOWER_STYLE_GUARD=1 cargo test -p noshape --test all style_guard::\n");
    for (name, counts) in today() {
        for (kind, instead) in KINDS {
            let now = counts.get(kind).copied().unwrap_or(0);
            let limit = allowed.get(&(name.clone(), kind.into())).copied().unwrap_or(0);
            if now > limit {
                over.push(format!("crates/{name} has {now} of the kind \"{kind}\", {limit} are allowed: use {instead}"));
            }
            if limit.min(now) > 0 {
                table += &format!("{name} {kind} {}\n", limit.min(now));
            }
        }
    }
    if lower {
        std::fs::write(&file, table).unwrap();
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

#[test]
fn it_sees_what_is_typed_in() {
    let kinds = |line: &str| {
        let mut kinds = Vec::new();
        typed_in(line, |kind| kinds.push(kind));
        kinds
    };
    assert_eq!(kinds(".bg(rgb(0xffffff)).p(px(4.)).rounded(px(3.)).opacity(0.5)"), ["colour", "size", "radius", "size", "opacity"]);
    assert_eq!(kinds(".rounded_md().shadow_lg().font_weight(FontWeight::BOLD).child(gpui::white())"), ["radius", "shadow", "font", "colour"]);
    assert_eq!(kinds(".bg(t.surface.panel).p(px(t.space.s2)).w(px(0.)).rounded(t.radius.control) // px(4.)"), [""; 0]);
    assert_eq!(kinds(".border_2().border_1().shadow(vec![ring(spread_radius: px(2.))])"), ["ring", "ring", "size"]);
    assert_eq!(kinds("spread_radius: px(0.)"), [""; 0]);
    assert_eq!(kinds(".h(px(26.)).h(px(4.)).size(px(200.)).h(px(step.height)).w(px(26.))"), ["height", "size", "size", "size", "size"]);
    let mut counts = Counts::new();
    count("a(px(1.));\n#[cfg(test)]\nmod tests {\n    fn f() {\n        px(2.);\n    }\n}\nb(px(3.));\n", &mut counts);
    assert_eq!(counts, Counts::from([("size".into(), 2)]));
    let swatches = "a(0x111111);\npub const GRID: [u32; 2] = [\n    0x222222, 0x333333,\n];\nb(0x444444);";
    counts = Counts::new();
    count(&without(swatches, "GRID").unwrap(), &mut counts);
    assert_eq!(counts, Counts::from([("colour".into(), 2)]));
    assert_eq!(without(swatches, "GRI"), None);
    let group = "h_flex()\n    .gap(t.space.xs)\n    .gap_1()\n    .child(a.on_click(f))\n    .child(b.on_click(f))\n";
    for (source, dead) in [(group.to_string(), 1), (group.replace(".gap_1()", ".gap_1().joined()"), 0), (group.replace(".gap(t.space.xs)", ".joined()"), 0), (group.replace("b.on_click(f)", "b"), 0)] {
        let mut counts = Counts::new();
        count(&source, &mut counts);
        assert_eq!(counts.get("dead-space").copied().unwrap_or(0), dead, "{source}");
    }
    for (line, found) in [("d.with_animation(\"fade\", a, f)", true), ("let o = gpui_base::spring(id, 1., p, window, cx);", true), ("self.start_transition(1)", false), ("d.hover(|d| d.bg(fill))", false)] {
        assert_eq!(animated(line), found, "{line}");
    }
}
