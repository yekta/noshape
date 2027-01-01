//! The fingerprint by which an update keeps the results of the version before it (build/results_code.rs).

#[path = "../build/results_code.rs"]
mod code;

use code::{CRATES, FILES, includes, packages, plain, sources, tools, without_version};
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    plain(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("noshape-results-code-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, file: &str, text: &str) {
    let at = root.join(file);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

const LOCK: &str = r#"version = 4

[[package]]
name = "glam"
version = "0.30.0"
source = "registry+x"
checksum = "aa"

[[package]]
name = "noshape-app-core"
version = "0.4.1"
dependencies = [
 "glam",
]
"#;

/// A small repository with every covered crate.
fn small(name: &str) -> PathBuf {
    let root = scratch(name);
    let mut lock = LOCK.to_string();
    for c in CRATES {
        write(&root, &format!("crates/{c}/Cargo.toml"), "[dependencies]\n");
        write(&root, &format!("crates/{c}/src/lib.rs"), "pub fn made() {}\n");
        lock.push_str(&format!("\n[[package]]\nname = \"noshape-{c}\"\nversion = \"0.4.1\"\ndependencies = [\n \"glam\",\n]\n"));
    }
    for f in FILES {
        write(&root, f, "// a provider\n");
    }
    write(&root, "crates/sketch/src/text.rs", "static FACE: &[u8] = include_bytes!(\"../../app/assets/face.ttf\");\n");
    write(&root, "crates/app/assets/face.ttf", "a face");
    write(&root, "crates/app/assets/icon.svg", "an icon");
    write(&root, "crates/app/Cargo.toml", "[dependencies]\n");
    write(&root, "crates/app/src/main.rs", "fn main() {}\n");
    write(&root, "patches/occt/0001.patch", "a patch");
    write(&root, "Cargo.toml", "[workspace.package]\nversion = \"0.4.1\"\nedition = \"2024\"\n[profile.release]\nlto = \"thin\"\n");
    write(&root, "Cargo.lock", &lock);
    root
}

#[test]
fn what_computes_a_result_changes_the_fingerprint_and_nothing_else_does() {
    let root = small("changes");
    let code = || sources(&root).unwrap().0;
    let before = code();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    for (file, text) in [
        ("crates/app/src/main.rs", "fn main() { look() }\n".to_string()),
        ("crates/app/assets/icon.svg", "another icon".into()),
        ("Cargo.toml", manifest.replace("0.4.1", "0.4.2")),
        ("Cargo.lock", lock.replace("0.4.1", "0.4.2")),
    ] {
        write(&root, file, &text);
        assert_eq!(code(), before, "{file}");
    }
    let mut last = before;
    for (file, text) in [
        ("crates/kernel/cpp/boolean.cpp", "int cut();".to_string()),
        ("crates/units/src/lib.rs", "pub fn made() { otherwise() }\n".into()),
        ("crates/app/assets/face.ttf", "another face".into()),
        ("crates/app/Cargo.toml", "[dependencies]\nglam = { version = \"0.30\", features = [\"libm\"] }\n".into()),
        ("crates/ops/src/derived.rs", "// another provider\n".into()),
        ("patches/occt/0002.patch", "one more".into()),
        ("Cargo.toml", manifest.replace("thin", "fat")),
        ("Cargo.lock", lock.replace("\"aa\"", "\"bb\"")),
    ] {
        write(&root, file, &text);
        let now = code();
        assert_ne!(now, last, "{file}");
        last = now;
    }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn what_it_cannot_tell_leaves_no_fingerprint() {
    let root = small("unknown");
    write(&root, "crates/brep/src/lib.rs", "const TABLE: &str = include_str!(concat!(\"a\", \".txt\"));\n");
    assert!(sources(&root).unwrap_err().contains("isn't named"));
    write(&root, "crates/brep/src/lib.rs", "const TABLE: &str = include_str!(\"gone.txt\");\n");
    assert!(sources(&root).unwrap_err().contains("gone.txt"));
    write(&root, "crates/brep/src/lib.rs", "");
    sources(&root).unwrap();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    write(&root, "Cargo.lock", &lock.replace("source = \"registry+x\"\n", ""));
    assert_eq!(sources(&root).unwrap_err(), "glam isn't covered");
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_compilers_and_libraries_are_in_the_fingerprint() {
    let root = scratch("tools");
    write(&root, "lib/libTKernel.a", "a library");
    let told = |without: &str, flags: &str| {
        tools(&|name| {
            let value = match name {
                "RUSTC" | "CXX" => env!("CARGO").to_string(),
                "TARGET" => "x86_64-unknown-linux-gnu".into(),
                "OCCT_ROOT" => root.display().to_string(),
                "CXXFLAGS" => flags.into(),
                _ => return None,
            };
            (name != without).then_some(value)
        })
    };
    let before = told("", "-O2").unwrap();
    assert_eq!(told("", "-O2"), Ok(before));
    assert_ne!(told("", "-O3"), Ok(before));
    for gone in ["RUSTC", "TARGET", "OCCT_ROOT"] {
        assert!(told(gone, "-O2").is_err(), "{gone}");
    }
    write(&root, "lib/libTKernel.a", "the library, patched");
    assert_ne!(told("", "-O2"), Ok(before));
    std::fs::remove_file(root.join("lib/libTKernel.a")).unwrap();
    assert!(told("", "-O2").is_err());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn this_repositorys_sources_have_a_fingerprint() {
    let root = repository();
    let (_, files) = sources(&root).unwrap();
    for f in ["crates/app/assets/fonts/DMSans-Medium.ttf", "crates/featurescript/std/geometry.fs", "crates/kernel/cpp/boolean.cpp", FILES[0]] {
        assert!(files.contains(&root.join(f)), "{f}");
    }
    assert!(!files.iter().any(|f| f.starts_with(root.join("crates/app/src"))));
    assert!(includes(&root.join("crates/sketch/src/text.rs")).unwrap().iter().all(|f| f.is_file()));
    assert!(without_version(&std::fs::read_to_string(root.join("Cargo.toml")).unwrap()).contains("[profile.release]"));
    assert!(packages(&std::fs::read_to_string(root.join("Cargo.lock")).unwrap()).unwrap().len() > 100);
}

/// The code outside the covered crates that a result could come from: none but what is named here. Something new here
/// either gives the covered crates only data that is in the keys (add its name), or belongs in `FILES`.
#[test]
fn nothing_outside_the_fingerprint_computes_results() {
    let root = repository();
    let mut covered = String::new();
    let mut others = Vec::new();
    for c in std::fs::read_dir(root.join("crates")).unwrap().map(|e| e.unwrap()) {
        let name = c.file_name().to_string_lossy().into_owned();
        let mut stack = vec![c.path().join("src")];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).into_iter().flatten().map(|e| e.unwrap().path()) {
                let file = e.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
                if e.is_dir() {
                    stack.push(e);
                } else if file.ends_with(".rs") {
                    let text = std::fs::read_to_string(&e).unwrap();
                    if CRATES.contains(&name.as_str()) || FILES.contains(&file.as_str()) {
                        covered.push_str(&text);
                    } else if !file.contains("test") {
                        others.push((file, text));
                    }
                }
            }
        }
    }
    let hooks: Vec<&str> = covered
        .lines()
        .filter_map(|l| l.strip_prefix("pub fn set_"))
        .filter(|l| !l.contains("(ps: &mut") && !l.contains("(session: &mut") && !l.contains("(drawing: &mut"))
        .filter_map(|l| l.split(['(', '<']).next())
        .collect();
    assert!(hooks.contains(&"comma_decimal"), "{hooks:?}");
    let mut found: Vec<String> = Vec::new();
    for (file, text) in &others {
        for provider in ["DerivedProvider", "CustomFeatureProvider"] {
            if text.lines().any(|l| l.trim_start().starts_with("impl") && l.contains(&format!("{provider} for "))) {
                found.push(format!("{file} {provider}"));
            }
        }
        found.extend(hooks.iter().filter(|h| text.contains(&format!("::set_{h}("))).map(|h| format!("{file} set_{h}")));
    }
    found.sort();
    let known = [
        "crates/app-core/src/doc_files.rs set_default_author",
        "crates/app-core/src/i18n.rs set_localizer",
        "crates/app-core/src/user_units.rs set_comma_decimal",
        "crates/app/src/files.rs set_default_author",
        "crates/app/src/files.rs set_document_scanner",
        "crates/app/src/files.rs set_external_loader",
        "crates/app/src/main.rs set_external_tab_loader",
        // (A drawing's tables, no result.)
        "crates/drawing/src/drawing/tables.rs CustomFeatureProvider",
        "crates/feature-studio-ui/src/fs_profile.rs set_profiling",
        "crates/ops/src/doc.rs set_external_loader",
        "crates/ops/src/doc.rs set_external_tab_loader",
        "crates/ops/src/ops/featurestudio.rs set_profiling",
        "crates/ops/src/parity.rs set_next_feature_id",
        "crates/part-studio-ui/src/part_studio/mod.rs set_draft",
        "crates/preferences-ui/src/units_prefs.rs set_comma_decimal",
    ];
    assert_eq!(found, known, "see this test's note");
}
