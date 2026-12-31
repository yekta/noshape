//! Every text the source hands straight to what paints it (a child, a tooltip, a menu's row, a message) is translated.
//! Texts put together elsewhere are seen by the windows' own tests of their painted texts.

use std::path::{Path, PathBuf};

const CRATES: [&str; 12] = [
    "app", "app-core", "ui", "part-studio-ui", "assembly-ui", "drawing-ui", "variable-studio-ui", "feature-studio-ui", "history-ui", "release-ui", "start-ui",
    "preferences-ui",
];

/// What takes a text to show it, after at most [`BEFORE`] other values (an id, the window).
const SHOWS: [&str; 20] = [
    "child", "tooltip", "with_tool_tooltip", "with_rich_tooltip", "OsMenuItem::new", "label", "section", "heading", "text", "tr", "tr_filled", "placeholder",
    "set_placeholder", "primary_button", "cancel_button", "modal", "window_title", "DocEvent::Error", "DocEvent::Info", "request_save_path",
];
const BEFORE: usize = 3;

/// The languages whose tables leave no text out: one spelled alike in German or French has no row there.
const OWN_LETTERS: [&str; 4] = ["ja", "ko", "zh-CN", "zh-TW"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("read a source folder").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") && !["test", "ui_script", "perf_script"].iter().any(|own| name.contains(own)) {
            out.push(path);
        }
    }
}

/// The code of a file, without its comments and its tests.
fn code(file: &str) -> String {
    let end = file.find("#[cfg(test)]\nmod ").unwrap_or(file.len());
    file[..end].lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n")
}

/// The text a call's values start with, a 7 in the place of each value put into it.
fn text_of(args: &str) -> Option<String> {
    let mut rest = args.trim_start();
    for _ in 0..BEFORE {
        let after = rest.trim_start_matches(|c: char| c.is_ascii_lowercase() || "_&.".contains(c));
        match after.strip_prefix(',') {
            Some(next) if after.len() < rest.len() => rest = next.trim_start(),
            _ => break,
        }
    }
    let rest = rest.strip_prefix('&').unwrap_or(rest);
    let (filled, rest) = rest.strip_prefix("format!(").map_or((false, rest), |r| (true, r.trim_start()));
    let mut chars = rest.strip_prefix('"')?.chars().peekable();
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => match chars.next()? {
                'n' => text.push('\n'),
                'u' => {
                    let hex: String = chars.by_ref().take_while(|c| *c != '}').filter(|c| *c != '{').collect();
                    text.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
                }
                '\n' => while chars.next_if(|c| c.is_whitespace()).is_some() {},
                c => text.push(c),
            },
            '{' if filled && chars.next_if_eq(&'{').is_none() => {
                chars.by_ref().take_while(|c| *c != '}').for_each(drop);
                text.push(VALUE);
            }
            c => text.push(c),
        }
    }
}

const VALUE: char = '7';

/// Whether a text has a word to translate: not only an id ("part-studio"), the app's name, a sign ("Lzz"), or letters
/// that belong to a value ("7deg", "#width").
fn has_words(text: &str) -> bool {
    let is_id = text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
    let is_word = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() > 2 && w.to_lowercase().contains(['a', 'e', 'i', 'o', 'u']);
    !is_id && text.split_whitespace().any(|w| w != "Noshape" && !w.contains([VALUE, '#']) && is_word(w))
}

#[test]
fn a_calls_text_is_read() {
    assert_eq!(text_of("\"Save \\\"it\\\"\")").as_deref(), Some("Save \"it\""));
    assert_eq!(text_of("window, cx, &format!(\"{} of {n:.2} parts\", a))").as_deref(), Some("7 of 7 parts"));
    assert_eq!(text_of("name.clone())"), None);
    assert!(has_words("7 parts") && has_words("Noshape v7 is available") && has_words("Cut…"));
    assert!(["part-studio", "7deg", "7 — Noshape", "#myMaterial", "Lzz", "7-Mirrored", "mm"].iter().all(|t| !has_words(t)));
}

#[test]
fn every_text_handed_to_the_screen_is_translated() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    CRATES.iter().for_each(|name| sources(&crates.join(name).join("src"), &mut files));
    let mut texts = std::collections::BTreeMap::new();
    for path in &files {
        // (CRLF in a Windows checkout.)
        let code = code(&std::fs::read_to_string(path).expect("read a source file").replace("\r\n", "\n"));
        for (at, _) in code.match_indices('(') {
            let before = &code[..at];
            let shows = SHOWS.iter().any(|name| before.strip_suffix(name).is_some_and(|b| !b.ends_with(|c: char| c.is_alphanumeric() || c == '_')));
            if let Some(text) = shows.then(|| text_of(&code[at + 1..])).flatten().filter(|t| has_words(t)) {
                texts.entry(text).or_insert_with(|| format!("{}:{}", path.strip_prefix(&crates).unwrap_or(path).display(), before.lines().count()));
            }
        }
    }
    assert!(texts.len() > 800, "the source is read: {} texts", texts.len());
    let english: Vec<String> = texts.iter().filter_map(|(text, place)| {
        let missing = noshape_app_core::i18n::missing(text);
        missing.iter().any(|code| OWN_LETTERS.contains(code)).then(|| format!("{place}: {text:?}: {}", missing.join(" ")))
    }).collect();
    assert!(english.is_empty(), "{} texts without a translation; add a row to crates/app/assets/i18n/own-<code>.tsv for each language:\n{}", english.len(), english.join("\n"));
}
