//! Git::sparse_add: widen a folder's sparse paths. It asks ccvcslib's question 66 (`add_paths`) in the folder.

use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

impl Git {
    /// Adds `paths` (whole folders) to the cone of `folder`, a sparse worktree of this repository, and fills them; no
    /// paths adds nothing. A folder that is not sparse is git's error. A path that is empty, holds a line break (`\n`
    /// or `\r`) or a NUL, or starts with `-` is an error before git runs.
    pub fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        in_folder(folder, || GitVcs::default().add_paths(folder, paths))
    }
}
