use crate::{EntryKind, GitError};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeEntryError {
    NotABlob { path: PathBuf, kind: EntryKind },
    Git(GitError),
}

impl std::error::Error for TreeEntryError {}
