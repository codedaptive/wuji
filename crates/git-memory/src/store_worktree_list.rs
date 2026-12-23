use crate::store::Store;
use std::path::Path;
use wuji_types::{GitError, Worktree};

impl Store {
    pub(crate) fn worktree_list(&self, top: &Path) -> Result<Vec<Worktree>, GitError> {
        let linked = self.folders.keys().map(|path| path.as_path()).filter(|path| *path != top);
        std::iter::once(top).chain(linked).map(|path| {
            let (branch, head) = self.head(path)?;
            Ok(Worktree {
                path: path.to_owned(),
                head,
                detached: branch.is_none(),
                branch,
                bare: false,
                prunable: false,
                admin_dir: (path != top).then(|| top.join(".git/worktrees").join(path.file_name().unwrap_or_default())),
            })
        }).collect()
    }
}
