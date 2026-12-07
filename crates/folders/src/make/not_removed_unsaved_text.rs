//! How a NotRemovedUnsaved refusal reads: the folder, and either its unsaved work or the files the snapshot size cap
//! refused, then the next step.
//! Tested by not_removed_unsaved_text_tests.

use std::path::{Path, PathBuf};

/// With no refused file, the unsaved text; with refused files, names them, joined with ", ", and the cap (in bytes,
/// when known).
pub(crate) fn not_removed_unsaved_text(path: &Path, refused: &[PathBuf], cap: Option<u64>) -> String {
    if refused.is_empty() {
        return format!(
            "{} holds work that is not saved; the folder was not removed; next step: have the folder's agent run \
             ccwuji save, then repeat",
            path.display()
        );
    }
    format!(
        "{} holds files the snapshot size cap{} refused: {}; they are in no snapshot, so the folder was not removed; \
         next step: have the folder's agent move or delete them and run ccwuji save, then repeat",
        path.display(),
        cap.map_or(String::new(), |n| format!(" ({n} bytes)")),
        refused.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
    )
}
