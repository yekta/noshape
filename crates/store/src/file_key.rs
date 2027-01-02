//! Which file a path names: a file keeps its key when it is renamed or moved on its volume; a copy of it has another.

use std::path::Path;

/// The file's number on its volume and when it was made, where the system tells.
pub fn file_key(path: &Path) -> Option<String> {
    let made = std::fs::metadata(path).ok()?.created().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    Some(format!("{}:{made}", on_volume(path)?.1))
}

/// Whether two files (or folders) are on one volume; false when one isn't there.
pub fn same_volume(a: &Path, b: &Path) -> bool {
    matches!((on_volume(a), on_volume(b)), (Some(a), Some(b)) if a.0 == b.0)
}

/// The path's volume and its number there.
#[cfg(unix)]
fn on_volume(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).ok()?;
    Some((m.dev(), m.ino()))
}

#[cfg(windows)]
fn on_volume(path: &Path) -> Option<(u64, u64)> {
    let info = winapi_util::file::information(winapi_util::Handle::from_path_any(path).ok()?).ok()?;
    Some((info.volume_serial_number(), info.file_index()))
}

#[cfg(not(any(unix, windows)))]
fn on_volume(_: &Path) -> Option<(u64, u64)> {
    None
}
