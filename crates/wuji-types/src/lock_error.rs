use std::path::PathBuf;

use crate::LockRecord;

#[derive(Debug)]
pub enum LockError {
    Held {
        path: PathBuf,
        holder: LockRecord,
        removed_guards: Vec<LockRecord>,
    },
    TakeoverInProgress {
        path: PathBuf,
        holder: LockRecord,
        removed_guards: Vec<LockRecord>,
    },
    NotOurs {
        path: PathBuf,
        holder: Option<LockRecord>,
    },
    Contended {
        path: PathBuf,
        removed_guards: Vec<LockRecord>,
    },
    BadName(String),
    BadRecord(String),
    Malformed {
        path: Option<PathBuf>,
        reason: String,
        removed_guards: Vec<LockRecord>,
    },
    HostUnknown(String),
    Io {
        path: PathBuf,
        source: std::io::Error,
        removed_guards: Vec<LockRecord>,
    },
}
