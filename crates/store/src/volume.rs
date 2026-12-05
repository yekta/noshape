//! Where a document's file lives: a local disk or a network drive (an SMB, AFP, NFS, WebDAV or SSHFS share, a
//! Windows network drive). SQLite's write-ahead log needs its `-shm` index mapped into memory, which network drives
//! can't do ("unable to open database file"), so a document on one is opened without it: journal_mode=DELETE and
//! locking_mode=EXCLUSIVE, one computer editing it at a time.

use std::path::{Path, PathBuf};

/// The kind of drive a file is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Volume {
    Local,
    /// A network drive, named as its user knows it ("//server/share", "/Volumes/Projects", "Z:").
    Network(String),
}

/// How SQLite opens a document on a volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalSettings {
    pub journal_mode: &'static str,
    /// `None`: SQLite's default (NORMAL).
    pub locking_mode: Option<&'static str>,
    pub synchronous: &'static str,
}

impl Volume {
    pub fn is_network(&self) -> bool {
        matches!(self, Volume::Network(_))
    }

    /// WAL on a local disk (readers never block the writer); on a network drive the rollback journal, the file
    /// locked by its one writer, every commit flushed.
    pub fn journal_settings(&self) -> JournalSettings {
        match self {
            Volume::Local => JournalSettings { journal_mode: "WAL", locking_mode: None, synchronous: "NORMAL" },
            Volume::Network(_) => JournalSettings { journal_mode: "DELETE", locking_mode: Some("EXCLUSIVE"), synchronous: "FULL" },
        }
    }
}

/// Paths whose volume a test decides ([`force_volume`]).
static FORCED: std::sync::Mutex<Vec<(PathBuf, Volume)>> = std::sync::Mutex::new(Vec::new());

/// Treats the file at `path` as on `volume` (`None` = detect it again): tests of the network mode on a local disk.
pub fn force_volume(path: impl AsRef<Path>, volume: Option<Volume>) {
    let Ok(mut f) = FORCED.lock() else { return };
    let path = path.as_ref();
    f.retain(|(p, _)| p != path);
    if let Some(v) = volume {
        f.push((path.to_path_buf(), v));
    }
}

/// The volume the file at `path` is on (its folder's when it doesn't exist yet); `Local` when it can't be told.
pub fn volume_of(path: &Path) -> Volume {
    if let Some(v) = FORCED.lock().ok().and_then(|f| f.iter().find(|(p, _)| p == path).map(|(_, v)| v.clone())) {
        return v;
    }
    let existing = if path.exists() { Some(path) } else { path.parent().filter(|p| p.exists()) };
    let Some(at) = existing else { return Volume::Local };
    let at = std::fs::canonicalize(at).unwrap_or_else(|_| at.to_path_buf());
    detect(&at).map_or(Volume::Local, Volume::Network)
}

#[cfg(target_os = "macos")]
fn detect(path: &Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: a zeroed statfs is a valid out-buffer; `c` is a NUL-terminated path.
    let mut s: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let text = |chars: &[libc::c_char]| {
        let bytes: Vec<u8> = chars.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    matches!(text(&s.f_fstypename).as_str(), "smbfs" | "afpfs" | "nfs" | "webdav").then(|| text(&s.f_mntonname))
}

#[cfg(target_os = "linux")]
fn detect(path: &Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    const NFS: u64 = 0x6969;
    const SMB: u64 = 0x517b;
    const CIFS: u64 = 0xff53_4d42;
    const SMB2: u64 = 0xfe53_4d42;
    const FUSE: u64 = 0x6573_5546;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: a zeroed statfs is a valid out-buffer; `c` is a NUL-terminated path.
    let mut s: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    // f_type is signed on some targets: compare its 32 bits.
    let magic = s.f_type as u64 & 0xffff_ffff;
    if ![NFS, SMB, CIFS, SMB2, FUSE].contains(&magic) {
        return None;
    }
    // The mount holding the path (the longest mount point above it): its source names the share; a FUSE file
    // system is a network drive only when it is SSHFS.
    let mounts = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    let mount = mounts
        .lines()
        .filter_map(|l| {
            let mut f = l.split(' ');
            let (source, point, kind) = (f.next()?, f.next()?, f.next()?);
            path.starts_with(point.replace("\\040", " ")).then_some((source, point, kind))
        })
        .max_by_key(|(_, point, _)| point.len());
    match mount {
        Some((_, _, kind)) if magic == FUSE && kind != "fuse.sshfs" => None,
        Some((source, _, _)) => Some(source.replace("\\040", " ")),
        None if magic == FUSE => None,
        None => Some(path.display().to_string()),
    }
}

#[cfg(windows)]
fn detect(path: &Path) -> Option<String> {
    use std::path::{Component, Prefix};
    const DRIVE_REMOTE: u32 = 4;
    let Some(Component::Prefix(prefix)) = path.components().next() else { return None };
    match prefix.kind() {
        Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
            Some(format!(r"\\{}\{}", server.to_string_lossy(), share.to_string_lossy()))
        }
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
            let root = windows::core::HSTRING::from(format!("{}:\\", letter as char));
            // SAFETY: `root` is a NUL-terminated wide string for the call's duration.
            let kind = unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(&root) };
            (kind == DRIVE_REMOTE).then(|| format!("{}:", letter as char))
        }
        _ => None,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn detect(_: &Path) -> Option<String> {
    None
}
