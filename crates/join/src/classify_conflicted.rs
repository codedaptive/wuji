use crate::conflicted_entry::ConflictedEntry;
use wuji_types::{EntryKind, GitError, Oid, TreeEntryError};
use std::path::Path;

/// A blob at `file` is Write, no entry is Absent and a NotABlob refusal of kind Commit naming `file` is Gitlink.
/// Any other NotABlob (a folder, another type or another path) is returned as the GitError gitio's From gives it,
/// and a Git refusal as its GitError unchanged.
/// It is join's rule for which conflicted paths a resolve's first run writes, skips as absent or lists as gitlinks.
pub(crate) fn classify_conflicted(
    file: &Path,
    entry: Result<Option<Oid>, TreeEntryError>,
) -> Result<ConflictedEntry, GitError> {
    match entry {
        Ok(Some(_)) => Ok(ConflictedEntry::Write),
        Ok(None) => Ok(ConflictedEntry::Absent),
        Err(TreeEntryError::NotABlob { path, kind: EntryKind::Commit }) if path == file => {
            Ok(ConflictedEntry::Gitlink)
        }
        Err(error) => Err(GitError::from(error)),
    }
}
