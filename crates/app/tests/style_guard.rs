//! Looks come from the theme: colours, sizes, radii, shadows, opacities and fonts typed into the UI crates may only
//! become fewer (docs/DESIGN.md). style_guard.txt holds each crate's counts; a migrated crate is at zero and stays there.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Counts = BTreeMap<String, usize>;

const KINDS: [(&str, &str); 11] = [
    ("ring", "noshape_ui::focus_ring, or cell_frame in a table"),
    ("colour", "a role of the theme: noshape_ui::role::text_primary()"),
    ("size", "noshape_theme::current().size, .space or .font.size"),
    ("height", "a component of noshape_ui, or a step: noshape_theme::current().size.sm.height"),
    ("radius", "noshape_theme::current().radius"),
    ("shadow", "noshape_theme::current().shadow"),
    ("opacity", "noshape_theme::current().opacity, or a role that already has the right strength"),
    ("font", "noshape_theme::current().font"),
    ("dead-space", ".joined() beside the gap, or a group of noshape_ui: no room between two things to click may be dead"),
    ("tiny-button", "a button of noshape_ui that fills the end or the start of its row or field: row_end, field_x, pick_x, title_fold, row_fold (user 12-28: no tiny icon button without room around it)"),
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

/// The kit's own steps (`gap_2`, `px_1p5`, `text_xs`): a typed-in number under another name.
fn step_of_the_kit(word: &str) -> bool {
    let Some((name, step)) = word.rsplit_once('_') else { return false };
    let room = ["p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb", "ml", "mr", "gap", "gap_x", "gap_y", "h", "w", "size", "top", "left", "right", "bottom"];
    let number = step.replace('p', ".").parse::<f32>().is_ok_and(|n| n > 0.);
    name == "text" && matches!(step, "xs" | "sm" | "base" | "lg" | "xl") || number && room.contains(&name)
}

/// `if … { n } else { m }` with two numbers, `argument` starting at the `if`: a size chosen between two typed-in ones.
/// (One that asks for the new look keeps Classic's own number in its other half.)
fn one_of_two(argument: &str) -> bool {
    let Some((condition, rest)) = argument.strip_prefix("if ").and_then(|a| a.split_once(" { ")) else { return false };
    let Some((first, second)) = rest.split_once(" } else { ") else { return false };
    let number = |n: &str| n.trim_start_matches('-').parse::<f32>().is_ok();
    condition != "new" && !condition.contains("floating()") && number(first) && second.split(" }").next().is_some_and(number)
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
            "px" | "rems" if (number && !zero) || argument.is_some_and(one_of_two) => found("size"),
            _ if method && nothing && step_of_the_kit(word) => found("size"),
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
    // A gap further along the line is that of the element which begins there: only what stands deeper is in it.
    let start = line.trim_start();
    let own = [".gap", ".when(", ".map("].iter().any(|call| start.starts_with(call));
    let rest = lines[at + 1..].iter().take_while(|l| l.trim().is_empty() || indent(l) > depth || own && indent(l) == depth);
    let mut clicks = 0;
    // What a click on the element itself does, and its right-click menu, aren't things in it.
    let mut itself = false;
    for l in rest {
        if indent(l) == depth {
            if l.contains(".joined()") {
                return false;
            }
            let call = l.trim_start();
            itself = call.starts_with(".on_") || call.split('(').next().is_some_and(|name| name.ends_with("context_menu"));
        }
        clicks += usize::from(!itself && (l.contains(".on_click(") || l.contains(".on_mouse_down(")));
    }
    clicks > 1
}

/// The calls of a builder, `chain` starting right after its first `div()`: each one's name and what stands in its brackets.
fn calls(chain: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let mut rest = chain;
    while let Some(call) = rest.trim_start().strip_prefix('.') {
        let name = &call[..call.bytes().take_while(|c| is_word(*c)).count()];
        let Some(open) = call[name.len()..].strip_prefix('(') else { break };
        let (mut deep, mut quoted, mut escaped) = (1, false, false);
        let end = open.bytes().position(|c| {
            match c {
                _ if escaped => escaped = false,
                b'\\' if quoted => escaped = true,
                b'"' => quoted = !quoted,
                b'(' if !quoted => deep += 1,
                b')' if !quoted => deep -= 1,
                _ => {}
            }
            deep == 0
        });
        let Some(end) = end else { break };
        found.push((name, open[..end].trim()));
        rest = &open[end + 1..];
    }
    found
}

/// Whether `argument` is an icon and nothing else.
fn is_sign(argument: &str) -> bool {
    let sign = |call: &str| call.ends_with("glyph") || call.ends_with("icon") || call.ends_with("_arrow") || call.ends_with("Icon::new");
    let drawn = argument.split('(').next().is_some_and(sign);
    drawn || argument.starts_with("if ") && !argument.contains("div()") && argument.match_indices('(').any(|(at, _)| sign(&argument[..at]))
}

/// Whether `argument` of a `map` or `when` hands the element to a shared part, or asks for the new look.
fn shared_part(argument: &str) -> bool {
    let shared = |part: &str| part.starts_with("noshape_ui::") || part.starts_with("crate::ui::") || part.starts_with("os::") || part.starts_with("crate::os_ui::");
    let Some((_, closure)) = argument.split_once('|') else { return shared(argument.rsplit(", ").next().unwrap_or(argument)) };
    let Some((element, body)) = closure.split_once("| ") else { return false };
    let handed = |at: usize| {
        let named = body[..at].rfind(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').map_or(0, |before| before + 1);
        shared(&body[named..at]) && !body[at + 1 + element.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')
    };
    argument.contains("noshape_ui::floating()") || body.match_indices(&format!("({element}")).any(|(at, _)| handed(at))
}

/// Whether an element that begins in `lines[at]` takes a click for itself and holds a bare sign: one without words beside
/// it, a shared button around it, a branch for the new look, or a size and an answer to the pointer of its own.
fn tiny_button(lines: &[&str], at: usize) -> bool {
    let line = lines[at];
    ["div()", "h_flex()", "v_flex()"].iter().flat_map(|start| line.match_indices(start)).any(|(from, start)| {
        if line[..from].ends_with(|c: char| c == '_' || c == '.' || c.is_alphanumeric()) || line[..from].contains("//") {
            return false;
        }
        let mut chain = line[from + start.len()..].to_string();
        for next in lines[at + 1..].iter().take(120).filter(|l| !l.trim_start().starts_with("//")) {
            chain.push('\n');
            chain.push_str(next);
        }
        let calls = calls(&chain);
        let has = |names: &[&str]| calls.iter().any(|(name, _)| names.contains(name));
        let held: Vec<&str> = calls.iter().filter(|(name, _)| matches!(*name, "child" | "children" | "when_some")).map(|(_, held)| *held).collect();
        let answers = has(&["hover", "on_hover", "group_hover"]) || calls.iter().any(|(name, then)| *name == "when" && then.contains(".hover("));
        let own = has(&["size", "h", "h_full", "size_full"]) && answers;
        let shared = calls.iter().any(|(name, argument)| matches!(*name, "map" | "when") && shared_part(argument));
        has(&["on_click"]) && matches!(held[..], [sign] if is_sign(sign)) && !own && !shared
    })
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
        if tiny_button(&all, at) {
            *counts.entry("tiny-button".into()).or_default() += 1;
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
const PICKED_COLOURS: [(&str, &str); 18] = [
    ("scene/src/graphics_prefs.rs", "DEFAULTS"),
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
    ("thickness.rs", "UNKNOWN"),
    ("release_thumbs.rs", "COMPARE_A"),
    ("release_thumbs.rs", "COMPARE_B"),
    ("release_thumbs.rs", "COMPARE_SAME"),
    ("start_thumbnail.rs", "GROUND"),
];

/// Behaviour, not a look: where something stands from the pointer and how wide a strip a drag takes hold of, measured in
/// live and the same in every theme (file, constant).
const MEASURED: [(&str, &str); 29] = [
    ("app-core/src/os_ui.rs", "ALIGN_RIGHT_WITHIN"),
    ("app-core/src/ui.rs", "LIST_ROW_INSET"),
    ("app-core/src/os_menu.rs", "FLIP_AT"),
    ("app-core/src/os_menu.rs", "NEAR_POINTER"),
    ("app-core/src/os_menu.rs", "SUBMENU_LEAST"),
    ("app-core/src/os_menu.rs", "MENU_AT_POINTER"),
    ("app-core/src/os_menu.rs", "MENU_AT_ROW"),
    ("app-core/src/ui.rs", "LEFT_GRIP"),
    ("app-core/src/ui.rs", "RIGHT_GRIP"),
    ("app-core/src/ui.rs", "COLUMN_GRIP"),
    ("app-core/src/ui.rs", "PANEL_TOP"),
    ("app-core/src/ui.rs", "PANEL_FLOOR"),
    ("app-core/src/ui.rs", "TIP_UNDER_BAR"),
    ("app-core/src/ui.rs", "TOOL_TIP_GAP"),
    ("app-core/src/ui.rs", "TIP_MARGIN"),
    ("part_studio/mod.rs", "PILL_BESIDE"),
    ("part_studio/mod.rs", "SECTION_FROM_DIALOG"),
    ("part_studio/mod.rs", "PARTS_GRIP"),
    ("part_studio/behaviors.rs", "PALETTE_TOP"),
    ("app-core/src/config_box.rs", "BOX_GRIP"),
    ("part_studio/sheet_metal_panel.rs", "BENDS_GRIP"),
    ("src/feature_dialog.rs", "DIALOG_GRIP"),
    ("part_studio/view_cube.rs", "MENU_BELOW"),
    ("part_studio/create_selection.rs", "FIELD_BELOW"),
    ("part_studio/create_selection.rs", "FIRST_FIELD"),
    ("part_studio/create_selection.rs", "FLATTEN_TOP"),
    ("part_studio/create_selection.rs", "KEPT_IN"),
    ("release-ui/src/release_dialog.rs", "SPLIT_GRIP"),
    ("release-ui/src/release_dialog.rs", "EDGE_GRIP"),
];

/// Draws nothing: the scripts the picture tests drive the app with.
const NO_LOOK: [&str; 2] = ["ui_script.rs", "smoke.rs"];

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
    for (_, name) in PICKED_COLOURS.iter().chain(&MEASURED).filter(|(at, _)| file.ends_with(at)) {
        source = without(&source, name).unwrap_or_else(|| panic!("{} has no constant {name} any more: take it out of the list", file.display()));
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
        files.retain(|file| !THEME_TABLES.iter().chain(&PICTURES).chain(&NO_LOOK).any(|table| file.ends_with(table)));
        let counts: &mut Counts = all.entry(name).or_default();
        for file in files {
            count(&looks(&file), counts);
        }
    }
    all
}

/// The lines that grey a button out while it is switched on: `pane_push`'s second argument is whether it can be used.
fn switched_by_greying(source: &str) -> Vec<&str> {
    source.lines().filter(|line| line.split("pane_push(").skip(1).any(|call| call.split(')').next().is_some_and(|args| args.contains(", !")))).collect()
}

#[test]
fn a_switched_on_button_is_lit_and_not_greyed() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut wrong = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap().flatten() {
        let mut files = Vec::new();
        if entry.file_name().to_string_lossy().ends_with("-ui") {
            sources(&entry.path().join("src"), &mut files);
        }
        for file in files {
            let source = std::fs::read_to_string(&file).unwrap();
            wrong.extend(switched_by_greying(&source).into_iter().map(|line| format!("{}: {}", file.display(), line.trim())));
        }
    }
    assert!(wrong.is_empty(), "a button that is on or off is `pane_toggle(button, on)`; `pane_push` takes whether it can be used:\n{}", wrong.join("\n"));
    assert_eq!(switched_by_greying("a(pane_push(d, !on));\nb(pane_push(d, usable));").len(), 1);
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
    assert_eq!(kinds(".gap_2().px_1p5().text_xs().p_0().size_full().w_full().text_center().border_1()"), ["size", "size", "size"]);
    assert_eq!(kinds(".pl(px(if child { 40. } else { 20. }))"), ["size"]);
    assert_eq!(kinds(".pl(px(if new { 0. } else { 3. })).h(px(if a { step } else { 4. })).pt(spaced(if a { 1. } else { 2. }))"), [""; 0]);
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
    for (source, dead) in [(group.to_string(), 1), (group.replace(".gap_1()", ".gap_1().joined()"), 0), (group.replace(".gap(t.space.xs)", ".joined()"), 0), (group.replace("b.on_click(f)", "b"), 0),
        (group.replace(".child(b.on_click(f))", ".on_click(f)"), 0), (group.replace(".gap_1()", ".child(h_flex().gap_1())"), 0)] {
        let mut counts = Counts::new();
        count(&source, &mut counts);
        assert_eq!(counts.get("dead-space").copied().unwrap_or(0), dead, "{source}");
    }
    let cross = "div()\n    .id(\"x\")\n    .child(crate::ui::glyph(\"ui-clear\", 8., ink))\n    .on_click(f)\n";
    for (source, tiny) in [(cross.to_string(), 1), (cross.replace(".id(\"x\")", ".map(noshape_ui::close_box)"), 0), (cross.replace("    .on_click(f)\n", ""), 0),
        (cross.replace(".on_click(f)", ".child(name)\n    .on_click(f)"), 0), (cross.replace(".child(crate::ui::glyph(\"ui-clear\", 8., ink))", ".map(|d| noshape_ui::pick_x(d, room, sign))"), 0),
        // On one line, any icon, whatever stands around it.
        ("row.child(div().id(\"help\").cursor_pointer().child(crate::assets::icon(\"help\", 14., cx)).on_click(f)).child(name)".into(), 1),
        (cross.replace("crate::ui::glyph(\"ui-clear\", 8., ink)", "if open { os::glyph(DOWN, 8., ink) } else { os::glyph(UP, 8., ink) }"), 1),
        (cross.replace(".id(\"x\")", ".map(|d| crate::ui_script::mark(d, || \"button:Close (x)\".into()))"), 1), (cross.replace(".id(\"x\")", ".hover(|d| d.bg(lit))"), 1),
        (cross.replace(".id(\"x\")", ".size(small)\n    .hover(|d| d.bg(lit))"), 0), (cross.replace(".id(\"x\")", ".when(new, noshape_ui::modal_close)"), 0),
        (cross.replace(".id(\"x\")", ".map(|d| if noshape_ui::floating() { d.p(room) } else { d })"), 0), (cross.replace(".id(\"x\")", ".map(|d| noshape_ui::quiet_icon(d))"), 0)] {
        let mut counts = Counts::new();
        count(&source, &mut counts);
        assert_eq!(counts.get("tiny-button").copied().unwrap_or(0), tiny, "{source}");
    }
    for (line, found) in [("d.with_animation(\"fade\", a, f)", true), ("let o = gpui_base::spring(id, 1., p, window, cx);", true), ("self.start_transition(1)", false), ("d.hover(|d| d.bg(fill))", false)] {
        assert_eq!(animated(line), found, "{line}");
    }
}
