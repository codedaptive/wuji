//! A folder's sparse list as Strings, for widen_waiting and narrow_waiting.
//! No unit test: it runs git; tests/folders/widen_narrow.rs covers it against `git sparse-checkout list`.

use std::path::Path;

use gitio::Git;

use crate::make::FolderError;

/// gitio's sparse_list of `folder`, each path converted with to_string_lossy (a byte sequence that is not UTF-8
/// becomes U+FFFD), in the order git lists them. A git error is Git.
pub(crate) fn sparse_listed(git: &Git, folder: &Path) -> Result<Vec<String>, FolderError> {
    Ok(git
        .sparse_list(folder)
        .map_err(FolderError::Git)?
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}
