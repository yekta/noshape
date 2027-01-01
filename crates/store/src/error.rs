use std::path::PathBuf;

use crate::{BlobHash, BranchId, MicroversionId, VersionId};

/// Store error.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("file already exists: {}", .0.display())]
    AlreadyExists(PathBuf),
    #[error("not a Noshape document")]
    NotADocument,
    #[error("document schema version {found} is newer than supported version {supported}")]
    NewerSchema { found: i64, supported: i64 },
    #[error("unknown microversion {0}")]
    UnknownMicroversion(MicroversionId),
    #[error("unknown branch {0}")]
    UnknownBranch(BranchId),
    #[error("unknown version {0}")]
    UnknownVersion(VersionId),
    #[error("name must not be empty")]
    EmptyName,
    #[error("the default branch cannot be deleted")]
    CannotDeleteDefaultBranch,
    #[error("document is open read-only")]
    ReadOnly,
    #[error("missing blob {0}")]
    MissingBlob(BlobHash),
    /// An older state kept as a difference ([`crate::older`]) that can't be made from it any more.
    #[error("this earlier state of the document is damaged and can't be read")]
    DamagedState(BlobHash),
    #[error("corrupt document: {0}")]
    Corrupt(String),
    #[error("the branch was changed outside the undo stack; undo history was cleared")]
    UndoStale,
    /// [`crate::Document::expect_head`]'s head moved: another writer committed first (merge with it, then commit again).
    #[error("another writer changed the document first")]
    HeadMoved,
    #[error("the document's file is closed between calls (resume it first)")]
    Suspended,
    /// Another computer has the document open on a network drive (its writer holds the file's lock).
    #[error("This document is open on another computer.")]
    OpenElsewhere,
    /// The network drive the document is on failed it, said plainly.
    #[error("The document couldn't be opened from the network drive {drive}: {reason}.")]
    NetworkDrive { drive: String, reason: String },
}

pub type Result<T, E = StoreError> = std::result::Result<T, E>;
