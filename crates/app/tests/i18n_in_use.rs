//! The generated translation tables hold no text the app never shows: a long English text (60 letters or more), or one
//! naming Onshape, stands in our source or in the feature specs. In doubt a row passes: a text put together at run time
//! is known by either end of its longest fixed part.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Bytes compared at either end of a text.
const END: usize = 20;
/// A shorter end can't be told from other text: its row passes.
const SHORTEST: usize = 8;

/// Lower case, straight quotes, escapes and line breaks as single spaces; `each` hears of every place whose
/// [`SHORTEST`] bytes from there on have just been written, with those bytes as a number.
fn flat(text: &[u8], mut each: impl FnMut(usize, u64)) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(text.len());
    let (mut i, mut gap, mut last) = (0, false, 0u64);
    while i < text.len() {
        let mut c = text[i];
        i += 1;
        if c == b'\\' {
            if i < text.len() && text[i] == b'n' {
                i += 1;
                gap = true;
            }
            continue;
        }
        if c == b' ' || c == b'\n' || c == b'\t' || c == b'\r' {
            gap = true;
            continue;
        }
        if c == 0xe2 && text[i..].starts_with(&[0x80, 0x99]) {
            i += 2;
            c = b'\'';
        }
        if c.is_ascii_uppercase() {
            c += 32;
        }
        if gap && !out.is_empty() {
            last = last >> 8 | 0x20 << 56;
            out.push(b' ');
            if out.len() >= SHORTEST {
                each(out.len() - SHORTEST, last);
            }
        }
        gap = false;
        last = last >> 8 | (c as u64) << 56;
        out.push(c);
        if out.len() >= SHORTEST {
            each(out.len() - SHORTEST, last);
        }
    }
    out
}

/// The parts of a table's key between its `__name__` places and its line breaks.
fn fixed_parts(key: &str) -> Vec<String> {
    let mut parts = Vec::new();
    for line in key.split("\\n") {
        let mut rest = line;
        while let Some((before, after)) = rest.split_once("__") {
            let place = after.split_once("__").filter(|(name, _)| !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'));
            let Some((_, behind)) = place else { break };
            parts.push(before.to_string());
            rest = behind;
        }
        parts.push(rest.to_string());
    }
    parts
}

/// Both ends of a key's longest fixed part.
fn ends(key: &str) -> [Vec<u8>; 2] {
    let longest = fixed_parts(key).into_iter().map(|part| flat(part.as_bytes(), |_, _| {})).max_by_key(Vec::len).unwrap_or_default();
    let n = longest.len().min(END);
    [longest[..n].to_vec(), longest[longest.len() - n..].to_vec()]
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read the workspace").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.') && !name.starts_with("target") {
                sources(&path, out);
            }
        } else if (name.ends_with(".rs") || name.ends_with(".fs")) && !name.contains(".gen.") {
            out.push(path);
        }
    }
}

/// Where a text's first [`SHORTEST`] bytes stand in [`found`]'s table.
fn slot(start: u64) -> usize {
    (start.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 44) as usize
}

/// Which of `wanted`, each of [`SHORTEST`] bytes or more, stand in the source under `roots`.
fn found(roots: &[PathBuf], wanted: &HashSet<Vec<u8>>) -> HashSet<Vec<u8>> {
    let mut starts = vec![false; 1 << 20];
    for w in wanted {
        starts[slot(u64::from_le_bytes(w[..SHORTEST].try_into().expect("a text's first bytes")))] = true;
    }
    let lengths: HashSet<usize> = wanted.iter().map(Vec::len).collect();
    let mut files = Vec::new();
    for root in roots {
        sources(root, &mut files);
    }
    let in_file = |file: &PathBuf| {
        let mut places = Vec::new();
        let text = flat(&std::fs::read(file).expect("read a source file"), |at, start| {
            if starts[slot(start)] {
                places.push(at);
            }
        });
        places.into_iter().flat_map(|at| lengths.iter().filter_map(|n| wanted.get(text.get(at..at + n)?).cloned()).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    let next = AtomicUsize::new(0);
    let search = || std::iter::from_fn(|| files.get(next.fetch_add(1, Ordering::Relaxed))).flat_map(in_file).collect::<Vec<_>>();
    std::thread::scope(|s| {
        let threads: Vec<_> = (0..8).map(|_| s.spawn(search)).collect();
        threads.into_iter().flat_map(|t| t.join().expect("search the source")).collect()
    })
}

#[test]
fn the_translation_tables_hold_only_texts_of_the_app() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tables = workspace.join("crates/app/assets/i18n");
    let keys = |file: String| -> Vec<String> {
        let text = std::fs::read_to_string(tables.join(&file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        text.lines().filter_map(|l| l.split_once('\t')).map(|(key, _)| key.to_string()).collect()
    };
    let codes = ["zh-TW", "fr", "de", "zh-CN", "ja", "ko", "es", "it"];
    let specs: HashSet<String> = codes.iter().flat_map(|c| keys(format!("specs-{c}.tsv"))).collect();
    let checked: HashSet<String> = codes.iter().flat_map(|c| keys(format!("{c}.tsv"))).filter(|k| (k.chars().count() >= 60 || k.to_lowercase().contains("onshape")) && !specs.contains(k)).collect();
    assert!(checked.len() > 100, "the tables are read: {}", checked.len());
    let wanted: HashSet<Vec<u8>> = checked.iter().flat_map(|k| ends(k)).filter(|e| e.len() >= SHORTEST).collect();
    let hits = found(&[workspace.join("crates"), workspace.join("vendor/gpui-component")], &wanted);
    let mut unused: Vec<&String> = checked.iter().filter(|k| ends(k).iter().all(|e| e.len() >= SHORTEST && !hits.contains(e))).collect();
    unused.sort();
    assert!(unused.is_empty(), "{} texts of the generated tables stand nowhere in our source; take their rows out of every <code>.tsv: {unused:#?}", unused.len());
}
