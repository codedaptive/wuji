use crate::{folder_head_pair::folder_head_pair, store::Store};
use std::path::Path;
use wuji_types::{GitError, Worktree};

impl Store {
    pub(crate) fn worktree_list(&self, top: &Path) -> Result<Vec<Worktree>, GitError> {
        let linked = self.folders.keys().map(|path| path.as_path()).filter(|path| *path != top);
        std::iter::once(top).chain(linked).map(|path| {
            let (branch, head) = folder_head_pair(&self.folder(path)?.head, &self.refs);
            Ok(Worktree {
                path: path.to_owned(),
                head,
                detached: branch.is_none(),
                branch,
                bare: false,
                prunable: false,
                admin_dir: self.admin_dir(top, path),
            })
        }).collect()
    }
}
