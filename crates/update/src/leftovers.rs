//! Removing the updates that were downloaded and are no longer needed. Several copies of the app share the folder: one
//! that downloads an update or has it waiting for its restart holds a shared lock, removing needs the exclusive one.

use crate::{Kind, is_release};
use semver::Version;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LOCK: &str = "in-use.lock";
const PREPARING: &str = "prepare.lock";
const HELPER_LOGS: [&str; 2] = ["update-helper.log", "update-install.log"];

/// Remove the updates in `dir` that the running version `current` doesn't need: its own and older ones (a build that
/// isn't a release removes nothing). How many files and folders went; None when it has to wait (an update is in use or
/// being installed).
pub fn remove_old(dir: &Path, current: &str) -> Option<usize> {
    match Version::parse(current) {
        Ok(current) if current.pre.is_empty() => remove(dir, &|v| *v <= current),
        _ => Some(0),
    }
}

pub(crate) fn remove(dir: &Path, old: &dyn Fn(&Version) -> bool) -> Option<usize> {
    // A folder that is a link leads out of the settings: left alone.
    if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Some(0);
    }
    let mut found: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().filter_map(|e| Some((download_of(&e)?, e.path()))).filter(|(v, _)| old(v)).collect();
    if found.is_empty() {
        return Some(0);
    }
    let lock = lock_file(dir, LOCK)?;
    lock.try_lock().ok()?;
    if helper_runs() {
        return None;
    }
    // Oldest first: the newest update's logs are the ones that stay.
    found.sort();
    Some(found.iter().filter(|(_, path)| remove_one(dir, path).is_ok()).count())
}

/// Held as long as an update in `dir` is needed: nothing is removed there meanwhile.
pub(crate) fn in_use(dir: &Path) -> Option<Arc<File>> {
    let lock = lock_file(dir, LOCK)?;
    lock.lock_shared().ok()?;
    Some(Arc::new(lock))
}

/// Whether a copy of the app holds [`in_use`].
pub(crate) fn is_in_use(dir: &Path) -> bool {
    lock_file(dir, LOCK).is_some_and(|lock| lock.try_lock().is_err())
}

/// Held while an update is downloaded and unpacked; waits for another copy of the app that does the same.
pub(crate) fn preparing(dir: &Path) -> Option<File> {
    let lock = lock_file(dir, PREPARING)?;
    lock.lock().ok()?;
    Some(lock)
}

/// The mark beside a folder that says its update was unpacked to the end.
pub(crate) fn unpacked(staged: &Path) -> PathBuf {
    let mut name = staged.as_os_str().to_owned();
    name.push(".done");
    name.into()
}

fn lock_file(dir: &Path, name: &str) -> Option<File> {
    File::options().create(true).truncate(false).write(true).read(true).open(dir.join(name)).ok()
}

/// The version of a download the updater left (an archive, an unfinished one, the folder it was unpacked into or that
/// folder's mark); None for anything else, links among them.
fn download_of(entry: &std::fs::DirEntry) -> Option<Version> {
    let (kind, name) = (entry.file_type().ok()?, entry.file_name());
    let name = name.to_str()?;
    let version = match name.strip_prefix("staged-") {
        Some(v) if kind.is_dir() => v,
        Some(v) if kind.is_file() => v.strip_suffix(".done")?,
        None if kind.is_file() => {
            let v = name.strip_prefix("noshape-")?.split('-').next()?;
            let ours = |archive: String| name == archive || Path::new(name) == unfinished(Path::new(&archive));
            Kind::installs().iter().filter_map(|k| k.asset_name(v)).any(ours).then_some(v)?
        }
        _ => return None,
    };
    is_release(version).then(|| Version::parse(version).ok())?
}

/// Where `dest` is written until its download is complete.
pub(crate) fn unfinished(dest: &Path) -> PathBuf {
    dest.with_extension("part")
}

fn remove_one(dir: &Path, path: &Path) -> std::io::Result<()> {
    if path.is_file() {
        return std::fs::remove_file(path);
    }
    // The helper writes its logs beside the new app.
    for log in HELPER_LOGS {
        if std::fs::symlink_metadata(path.join(log)).is_ok_and(|m| m.is_file()) {
            let _ = std::fs::rename(path.join(log), dir.join(log));
        }
    }
    std::fs::remove_dir_all(path)
}

/// Whether an update's helper runs, also an earlier version's; true when that can't be told.
fn helper_runs() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(processes) = std::fs::read_dir("/proc") else { return true };
        processes.flatten().filter_map(|p| std::fs::read(p.path().join("cmdline")).ok()).any(|c| String::from_utf8_lossy(&c).contains("update-helper.sh"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut list = if cfg!(windows) {
            let mut c = crate::quiet(r"WindowsPowerShell\v1.0\powershell.exe");
            c.args(["-NoProfile", "-NonInteractive", "-Command", "$ErrorActionPreference = 'Stop'; Get-CimInstance Win32_Process | ForEach-Object { $_.CommandLine }"]);
            c
        } else {
            let mut c = crate::quiet("/bin/ps");
            c.args(["-axww", "-o", "command="]);
            c
        };
        let Ok(out) = list.output() else { return true };
        let commands = String::from_utf8_lossy(&out.stdout);
        !out.status.success() || commands.contains("update-helper.sh") || commands.contains("update-helper.ps1")
    }
}
