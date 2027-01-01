//! The fingerprint of everything that computes a Part Studio's results: kept results (`persist.rs`) go on being used
//! by an update that leaves all of it as it was. Anything it can't read or doesn't know is an `Err`: no fingerprint.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::path::{Component, Path, PathBuf};

/// The crates whose code makes, keys, writes or reads a result.
pub const CRATES: [&str; 10] = ["brep", "custom", "featurescript", "kernel", "model-core", "model-data", "sketch", "store", "units", "workspace-hack"];
/// The providers of Derived sources and of external documents' studios, above those crates.
pub const FILES: [&str; 2] = ["crates/ops/src/derived.rs", "crates/ops/src/version_props.rs"];

/// What the sources under `root` (the repository) say, and each path read.
pub fn sources(root: &Path) -> Result<(u64, BTreeSet<PathBuf>), String> {
    let mut files = BTreeSet::new();
    for c in CRATES {
        files_in(&root.join("crates").join(c), &mut files)?;
    }
    files_in(&root.join("patches/occt"), &mut files)?;
    files.extend(FILES.iter().map(|f| root.join(f)));
    let mut included = BTreeSet::new();
    for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "rs") && !f.ends_with("build.rs")) {
        included.extend(includes(f)?);
    }
    files.extend(included);
    // (A dependency's features may come from any crate that asks for them.)
    for c in entries(&root.join("crates"))? {
        files.extend(Some(c.join("Cargo.toml")).filter(|t| t.is_file()));
    }
    let mut h = DefaultHasher::new();
    for f in &files {
        let name = f.strip_prefix(root).map_err(|_| format!("{} is outside the repository", f.display()))?;
        name.to_string_lossy().replace('\\', "/").hash(&mut h);
        read(f)?.hash(&mut h);
    }
    let (manifest, lock) = (root.join("Cargo.toml"), root.join("Cargo.lock"));
    without_version(&text(&manifest)?).hash(&mut h);
    packages(&text(&lock)?)?.hash(&mut h);
    files.extend([manifest, lock]);
    Ok((h.finish(), files))
}

/// What the compilers and the C++ libraries linked in say; `var` reads the build's environment.
pub fn tools(var: &dyn Fn(&str) -> Option<String>) -> Result<u64, String> {
    let mut h = DefaultHasher::new();
    let set = |name: &str| var(name).filter(|v| !v.is_empty());
    for name in ["TARGET", "PROFILE", "OPT_LEVEL", "CARGO_ENCODED_RUSTFLAGS", "CC", "CXX", "CFLAGS", "CXXFLAGS", "MACOSX_DEPLOYMENT_TARGET", "SDKROOT", "DEVELOPER_DIR", "VCToolsVersion", "WindowsSDKVersion"] {
        (name, set(name)).hash(&mut h);
    }
    said(&set("RUSTC").ok_or("no RUSTC")?, &["-vV"])?.hash(&mut h);
    let target = set("TARGET").ok_or("no TARGET")?;
    if target.contains("msvc") {
        set("VCToolsVersion").ok_or("the C++ compiler's version isn't known")?;
    } else {
        said(&set("CXX").unwrap_or_else(|| "c++".into()), &["--version"])?.hash(&mut h);
    }
    for (name, needed) in [("OCCT_ROOT", true), ("OPENNURBS_ROOT", false)] {
        let Some(dir) = set(name) else {
            if needed {
                return Err(format!("no {name}"));
            }
            continue;
        };
        let mut libraries = BTreeSet::new();
        files_in(Path::new(&dir), &mut libraries)?;
        libraries.retain(|f| f.extension().is_some_and(|e| e == "a" || e == "lib"));
        if libraries.is_empty() {
            return Err(format!("no libraries in {name}"));
        }
        for l in &libraries {
            l.file_name().hash(&mut h);
            read(l)?.hash(&mut h);
        }
    }
    Ok(h.finish())
}

fn said(program: &str, args: &[&str]) -> Result<String, String> {
    // ("ccache g++-15", or a path with spaces)
    let mut words: Box<dyn Iterator<Item = &str>> = if Path::new(program).is_file() { Box::new(std::iter::once(program)) } else { Box::new(program.split_whitespace()) };
    let out = std::process::Command::new(words.next().unwrap_or_default()).args(words).args(args).output().map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{program} {}: {}", args.join(" "), out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn read(f: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))
}

fn text(f: &Path) -> Result<String, String> {
    String::from_utf8(read(f)?).map_err(|e| format!("{}: {e}", f.display()))
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::read_dir(dir).and_then(|d| d.map(|e| Ok(e?.path())).collect()).map_err(|e| format!("{}: {e}", dir.display()))
}

fn files_in(dir: &Path, out: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    for e in entries(dir)? {
        if e.is_dir() {
            files_in(&e, out)?;
        } else {
            out.insert(e);
        }
    }
    Ok(())
}

/// The files `source` takes in with `include_str!` and the like.
pub fn includes(source: &Path) -> Result<Vec<PathBuf>, String> {
    let code = text(source)?;
    let mut out = Vec::new();
    for open in ["include!(", "include_str!(", "include_bytes!("] {
        for (at, _) in code.match_indices(open) {
            let rest = code[at + open.len()..].trim_start();
            if let Some(path) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
                // (A C++ header a bridge names from above its crate: the crate's own, as all of cpp/.)
                if !path.starts_with("noshape-kernel/cpp/") {
                    out.push(plain(&source.parent().unwrap_or(Path::new("")).join(path)));
                }
            } else if !rest.starts_with("concat!(env!(\"OUT_DIR\")") {
                // (What a build script made comes from the crate's own files.)
                return Err(format!("{}: an included file isn't named", source.display()));
            }
        }
    }
    Ok(out)
}

/// `p` without its "..".
pub fn plain(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        if c == Component::ParentDir {
            out.pop();
        } else {
            out.push(c);
        }
    }
    out
}

/// The workspace's Cargo.toml without the version a release gives it.
pub fn without_version(manifest: &str) -> String {
    let mut section = "";
    let mut kept = String::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            section = line.trim();
        }
        if section != "[workspace.package]" || !line.starts_with("version") {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// The packages in Cargo.lock that come from outside, as written there. Those without a checksum or a commit are this
/// repository's: an `Err` when the crates above need one that isn't among them.
pub fn packages(lock: &str) -> Result<Vec<&str>, String> {
    let all: Vec<&str> = lock.split("[[package]]").skip(1).map(str::trim).collect();
    let field = |p: &'_ str, name: &str| p.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(" = \"")?.strip_suffix('"').map(str::to_string));
    let mut named: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for p in &all {
        named.entry(field(p, "name").ok_or("a package without a name")?).or_default().push(p);
    }
    let ours: Vec<String> = CRATES.iter().map(|c| format!("noshape-{c}")).collect();
    // (workspace-hack names what other crates use, for its features alone.)
    let mut next: Vec<String> = ours.iter().filter(|c| *c != "noshape-workspace-hack").cloned().collect();
    let mut seen = BTreeSet::new();
    while let Some(name) = next.pop() {
        if !seen.insert(name.clone()) || name == "noshape-workspace-hack" {
            continue;
        }
        for p in named.get(&name).ok_or(format!("{name} isn't in Cargo.lock"))? {
            if !ours.contains(&name) && !p.contains("\nsource = ") {
                return Err(format!("{name} isn't covered"));
            }
            let needs = p.split("dependencies = [").nth(1).unwrap_or_default();
            next.extend(needs.split('"').skip(1).step_by(2).filter_map(|d| d.split(' ').next()).map(str::to_string));
        }
    }
    Ok(all.into_iter().filter(|p| p.contains("\nsource = ")).collect())
}
