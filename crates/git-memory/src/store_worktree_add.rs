use crate::{folder_head::FolderHead, folder_state::FolderState, impl_git_refs::full_ref,
    store::Store, store_worktree_fill::write_tree};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{FsEntryKind, GitError, Oid};

impl Store {
    pub(crate) fn worktree_add(
        &mut self, files: &dyn FileSystem, path: &Path, commit: &Oid, branch: Option<&str>,
    ) -> Result<(), GitError> {
        if self.folders.contains_key(path) {
            return Err(GitError::refusal(vec![], format!("already a worktree: {}", path.display())));
        }
        check_destination(files, path)?;
        let tree = self.commit_info(commit)?.tree.clone();
        let head = match branch {
            Some(name) => {
                if name.starts_with('-') {
                    return Err(GitError::refusal(vec![], format!("invalid branch: {name}")));
                }
                let reference = format!("refs/heads/{name}");
                full_ref(&reference)?;
                if self.refs.contains_key(&reference) {
                    return Err(GitError::refusal(vec![], format!("branch already exists: {name}")));
                }
                FolderHead::Branch(reference)
            }
            None => FolderHead::Detached(commit.clone()),
        };
        write_tree(self, files, path, &tree, None)?;
        if let FolderHead::Branch(reference) = &head {
            self.refs.insert(reference.clone(), commit.clone());
        }
        self.folders.insert(path.to_owned(), FolderState { head, index: Some(tree), sparse: None });
        Ok(())
    }
}

fn check_destination(files: &dyn FileSystem, path: &Path) -> Result<(), GitError> {
    let failure = |error: std::io::Error| GitError::refusal(vec![], format!("{}: {error}", path.display()));
    let Some(entry) = files.entry(path).map_err(failure)? else { return Ok(()) };
    if entry.kind != FsEntryKind::Folder || files.list(path).map_err(failure)?.is_some_and(|v| !v.is_empty()) {
        return Err(GitError::refusal(vec![], format!("{} already exists", path.display())));
    }
    Ok(())
}
