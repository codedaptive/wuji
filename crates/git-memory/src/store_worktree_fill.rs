use crate::{store::Store, write_tree::write_tree};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn worktree_fill(&mut self, files: &dyn FileSystem, folder: &Path) -> Result<(), GitError> {
        let Some(commit) = self.head(
            folder, &["read-tree", "--reset", "--no-sparse-checkout", "HEAD"],
            "fatal: failed to unpack tree object HEAD",
        )?.1 else { return Ok(()) };
        let tree = self.commit_info(&commit)?.tree.clone();
        write_tree(self, files, folder, &tree)?;
        self.folder_mut(folder)?.index = Some(tree);
        Ok(())
    }
}
