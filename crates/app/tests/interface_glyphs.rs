//! Every character the interface writes is in one of the fonts the app brings along: none is left to the system's
//! fonts, where it looks different on each system or is an empty box (languages' own names apart).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The characters a font file has a glyph for (its cmap's Windows Unicode table, format 4).
fn characters(font: &[u8]) -> BTreeSet<char> {
    let word = |at: usize| usize::from(u16::from_be_bytes([font[at], font[at + 1]]));
    let long = |at: usize| word(at) << 16 | word(at + 2);
    let cmap = (0..word(4)).map(|i| 12 + 16 * i).find(|at| &font[*at..at + 4] == b"cmap").map(|at| long(at + 8)).expect("a cmap");
    let records = (0..word(cmap + 2)).map(|i| cmap + 4 + 8 * i);
    let table = records.filter(|at| (word(*at), word(at + 2)) == (3, 1)).map(|at| cmap + long(at + 4)).find(|at| word(*at) == 4).expect("format 4");
    let (segments, ends) = (word(table + 6) / 2, table + 14);
    let (starts, deltas, offsets) = (ends + 2 * segments + 2, ends + 4 * segments + 2, ends + 6 * segments + 2);
    let mut found = BTreeSet::new();
    for s in 0..segments {
        let (start, end, delta, offset) = (word(starts + 2 * s), word(ends + 2 * s), word(deltas + 2 * s), word(offsets + 2 * s));
        for code in start..=end.min(0xFFFE) {
            let glyph = match offset {
                0 => (code + delta) & 0xFFFF,
                _ => word(offsets + 2 * s + offset + 2 * (code - start)),
            };
            if glyph != 0 {
                found.extend(u32::try_from(code).ok().and_then(char::from_u32));
            }
        }
    }
    found
}

/// The characters above ASCII in a source's texts, with their lines: comments and its own tests left out.
fn written(source: &str) -> Vec<(char, usize)> {
    let source = source.replace("\r\n", "\n");
    let source = source.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
    let mut found = Vec::new();
    for (line, text) in source.lines().enumerate() {
        let (mut quoted, mut escaped, mut before) = (false, false, ' ');
        for (at, c) in text.char_indices() {
            if !quoted && c == '/' && text[at..].starts_with("//") {
                break;
            }
            if c == '"' && !escaped && (quoted || before != '\'') {
                quoted = !quoted;
            }
            if escaped && c == 'u' {
                let code = text[at + 1..].strip_prefix('{').and_then(|t| t.split_once('}')).and_then(|(hex, _)| u32::from_str_radix(hex, 16).ok());
                found.extend(code.and_then(char::from_u32).map(|c| (c, line + 1)));
            }
            escaped = c == '\\' && !escaped;
            found.push((c, line + 1));
            before = c;
        }
    }
    // (A language's own name, "日本語", is the system's to draw.)
    found.retain(|(c, _)| !c.is_ascii() && !c.is_control() && !('\u{3000}'..='\u{D7FF}').contains(c));
    found
}

#[test]
fn every_character_the_interface_writes_has_a_glyph() {
    let app = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut drawn = BTreeSet::new();
    for font in std::fs::read_dir(app.join("assets/fonts")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ttf")) {
        drawn.extend(characters(&std::fs::read(font).unwrap()));
    }
    let mut missing: BTreeMap<char, String> = BTreeMap::new();
    for entry in std::fs::read_dir(app.parent().unwrap()).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !matches!(name.as_str(), "app" | "app-core" | "ui") && !name.ends_with("-ui") {
            continue;
        }
        let src = entry.path().join("src");
        let mut files = Vec::new();
        super::style_guard::sources(&src, &mut files);
        files.retain(|file| !super::style_guard::is_test_file(file.strip_prefix(&src).unwrap()));
        for file in files {
            for (c, line) in written(&std::fs::read_to_string(&file).unwrap()) {
                if !drawn.contains(&c) {
                    missing.entry(c).or_insert_with(|| format!("{c} (U+{:04X}) {}:{line}", u32::from(c), file.display()));
                }
            }
        }
    }
    assert!(missing.is_empty(), "add these to tools/fonts/make-symbol-font.py:\n{}", missing.into_values().collect::<Vec<_>>().join("\n"));
}

#[test]
fn it_sees_what_is_written() {
    let source = "// ⊞\nlet a = \"x // ↳\"; // ⊟\nlet b = ('\"', '\\u{21B5}', \"\\\\\"); // ⊠\n#[cfg(test)]\nmod tests { \"⊡\" }";
    assert_eq!(written(source), [('↳', 2), ('↵', 3)]);
    assert_eq!(written(&source.replace('\n', "\r\n")), written(source));
}
