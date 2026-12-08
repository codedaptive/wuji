//! blob_entry_kind: which kind Git::tree_with_blobs writes a path's new blob as, from the kind its base holds there.

use crate::{GitError, TreeEntryKind};
use ccvcslib::RevisionEntryKind;

/// A file stays a file and an executable file stays executable, as question 77's kind of the same name. A path the
/// base lacks, or holds as a link, a folder or a nested repository, is a refusal (no exit code) naming the path, and
/// for a path the base holds, the kind it holds, since its contents cannot be replaced by a file's blob.
pub(crate) fn blob_entry_kind(path: &str, kind: Option<TreeEntryKind>) -> Result<RevisionEntryKind, GitError> {
    match kind {
        Some(TreeEntryKind::File) => Ok(RevisionEntryKind::File),
        Some(TreeEntryKind::ExecutableFile) => Ok(RevisionEntryKind::ExecutableFile),
        None => Err(GitError::refusal(Vec::new(), format!("{path}: absent from the base tree"))),
        Some(other) => Err(GitError::refusal(Vec::new(), format!("{path}: the base tree holds a {other:?}, not a file"))),
    }
}
