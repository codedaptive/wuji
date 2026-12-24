use std::path::PathBuf;
use wuji_types::{Oid, OpenRequest};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZoneMove {
    Moved { zone: String, old: Oid, new: Oid, rebase: Vec<OpenRequest> },
    Current { zone: String, tip: Oid },
    Conflicted { zone: String, tip: Oid, commit: Oid, files: Vec<PathBuf> },
}
