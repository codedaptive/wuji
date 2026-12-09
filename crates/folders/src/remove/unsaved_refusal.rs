//! remove_set_aside's first check: the folder's work is saved and no file of it was refused by the snapshot size cap.

use std::path::{Path, PathBuf};

use crate::make::FolderError;

/// NotRemovedUnsaved for `folder` when `saved` is false or `refused` names any file; None otherwise. The caller
/// passes its saved flag as `saved` (cli reads it as whether the folder's tree, as snapshot builds it, equals its
/// branch tip's tree; ADR 0070) and the files snapshot refused as `refused`; a refused list refuses on its own as
/// well, since those files are in no snapshot. `cap` is the size cap in bytes, carried into the refusal's text.
pub(crate) fn unsaved_refusal(folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>) -> Option<FolderError> {
    if saved && refused.is_empty() {
        return None;
    }
    Some(FolderError::NotRemovedUnsaved {
        path: folder.to_path_buf(),
        refused: refused.to_vec(),
        cap,
    })
}
