//! kind_why: why a path is left whole for the kinds of its two entries. kind_why_tests covers each answer: two
//! files or two executable files, a new or deleted file or executable file, and a changed kind (a file against an
//! executable file, and a link, folder or nested repository against a file, its own kind, or an absent side).

use gitio::TreeEntryKind;

/// None when T's entry `t` and the folder's entry `folder` are both files or both executable files. Otherwise the
/// why the path is left whole: `a new file` when T has none and the folder holds a file or an executable file, `a
/// deleted file` when the folder has none and T holds a file or an executable file, and `a changed file kind` for
/// any other pair (a file against an executable file, or a link, folder or nested repository on either side).
pub(crate) fn kind_why(t: Option<TreeEntryKind>, folder: Option<TreeEntryKind>) -> Option<&'static str> {
    use TreeEntryKind::{ExecutableFile, File};
    match (t, folder) {
        (Some(File), Some(File)) | (Some(ExecutableFile), Some(ExecutableFile)) => None,
        (None, Some(File | ExecutableFile)) => Some("a new file"),
        (Some(File | ExecutableFile), None) => Some("a deleted file"),
        _ => Some("a changed file kind"),
    }
}
