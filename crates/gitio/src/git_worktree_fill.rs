//! Git::worktree_fill: write every file of a worktree's commit into its folder. It asks ccvcslib's question 65
//! (`fill_working_copy`) in the folder.

use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

impl Git {
    /// Fills `folder` (a worktree of this repository, such as one worktree_add left empty) with every file of its
    /// HEAD commit, whatever sparse settings apply (they stay as they are), so `status` there shows nothing. Fill only
    /// an empty worktree from worktree_add: local edits to tracked files are overwritten with the commit's, not
    /// refused. A folder that is not there is refused before git runs: no args, no code, stderr
    /// "no folder at <folder>" (in_folder).
    pub fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        in_folder(folder, || GitVcs::default().fill_working_copy(folder))
    }
}
