use std::path::PathBuf;

use crate::{GitError, LockError, Oid, RefMove};

#[derive(Debug)]
pub enum OplogError {
    Malformed { line: Option<usize>, reason: String },
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Git(GitError),
    Mixed {
        op_id: String,
        key: String,
        refs: Vec<(RefMove, Option<Oid>)>,
    },
    BadMove { refname: String, reason: String },
    Protected {
        refname: String,
        current: Option<Oid>,
        new: Oid,
        by: String,
    },
    NothingToUndo { refs: Vec<String> },
    MovedSince {
        op_id: String,
        refname: String,
        left: Option<Oid>,
        actual: Option<Oid>,
        moved_by: Option<(String, String)>,
    },
    UnknownOp { op_id: String },
    ValueUnknown { op_id: String, refname: String },
    NotOpen { op_id: String },
    EvidenceRecord { refname: String },
    Lock(LockError),
    StepRefused { why: String },
}
