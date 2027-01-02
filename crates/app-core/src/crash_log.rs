//! `crash.log` in the settings folder: what a crash (a bug of ours) left, for a user to send us. Names of documents and
//! parts stay out of it.

use std::collections::HashSet;
use std::io::Write as _;
use std::path::Path;
use std::sync::Mutex;

const FILE: &str = "crash.log";
/// A full log starts again, the last one kept beside it.
const MOST: u64 = 1 << 20;

/// Crashes are written from now on, as well as said on stderr.
pub fn install(version: String) {
    let said = std::panic::take_hook();
    let seen = Mutex::new(HashSet::new());
    std::panic::set_hook(Box::new(move |info| {
        said(info);
        let place = info.location().map(|l| l.to_string()).unwrap_or_default();
        // (The search for what crashed an assembly crashes it again and again.)
        if seen.lock().unwrap_or_else(|e| e.into_inner()).insert(place.clone()) {
            let trace = std::backtrace::Backtrace::force_capture();
            write(&crate::paths::config_dir(), &entry(&version, &place, info.payload(), &trace.to_string()));
        }
    }));
}

fn entry(version: &str, place: &str, payload: &(dyn std::any::Any + Send), trace: &str) -> String {
    // A text put together while running can hold a document's names: only the program's own.
    let said = payload.downcast_ref::<&'static str>().copied().unwrap_or("(text left out)");
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC");
    let thread = std::thread::current().name().unwrap_or("").to_string();
    format!("{now}  Noshape {version}, {} {}, thread \"{thread}\"\n{place}: {said}\n{trace}\n\n", std::env::consts::OS, std::env::consts::ARCH)
}

fn write(dir: &Path, entry: &str) {
    let file = dir.join(FILE);
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > MOST) {
        let _ = std::fs::rename(&file, dir.join("crash.old.log"));
    }
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(&file).and_then(|mut f| f.write_all(entry.as_bytes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_says_where_it_crashed_and_no_names() {
        let fixed: Box<dyn std::any::Any + Send> = Box::new("no entry found for key");
        let named: Box<dyn std::any::Any + Send> = Box::new(String::from("no part My secret bracket"));
        let e = entry("0.4.130", "solver.rs:2462:9", fixed.as_ref(), "0: solve");
        assert!(e.contains("Noshape 0.4.130") && e.contains("solver.rs:2462:9: no entry found for key\n0: solve"), "{e}");
        assert!(!entry("0.4.130", "eval.rs:1:1", named.as_ref(), "").contains("secret"));
    }

    #[test]
    fn a_full_log_starts_again() {
        let dir = std::env::temp_dir().join(format!("noshape-crash-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, "first\n");
        write(&dir, "second\n");
        assert_eq!(std::fs::read_to_string(dir.join(FILE)).unwrap(), "first\nsecond\n");
        write(&dir, &"x".repeat(MOST as usize));
        write(&dir, "third\n");
        assert_eq!(std::fs::read_to_string(dir.join(FILE)).unwrap(), "third\n");
        assert!(std::fs::read_to_string(dir.join("crash.old.log")).unwrap().starts_with("first\nsecond\nx"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
