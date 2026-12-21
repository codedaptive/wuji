use crate::{EntryKind, TreeEntryError};
use std::fmt;

impl fmt::Display for TreeEntryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TreeEntryError::NotABlob { path, kind } => write!(f, "not a blob: {path:?} is a {:?}", name(kind)),
            TreeEntryError::Git(error) => fmt::Display::fmt(error, f),
        }
    }
}

fn name(kind: &EntryKind) -> &str {
    match kind {
        EntryKind::Commit => "commit",
        EntryKind::Tree => "tree",
        EntryKind::Other(name) => name,
    }
}
