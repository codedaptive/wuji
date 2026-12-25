use crate::{folder_head::FolderHead, folder_state::FolderState, impl_git_refs::full_ref,
    io_refusal::io_refusal, store::Store};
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
        self.commit_info(commit)?;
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
        files.create_dir_all(path).map_err(io_refusal(path))?;
        if let FolderHead::Branch(reference) = &head {
            self.refs.insert(reference.clone(), commit.clone());
        }
        self.folders.insert(path.to_owned(), FolderState {
            admin: Some(self.admin_name(path)), head, index: None, sparse: None,
            ignored: Vec::new(), unmerged: Vec::new(), pins: Vec::new(),
        });
        Ok(())
    }

    fn admin_name(&self, path: &Path) -> String {
        let base = path.file_name().unwrap_or_default().to_string_lossy();
        let mut name = base.to_string();
        let mut suffix = 1usize;
        while self.folders.values().any(|state| state.admin.as_ref() == Some(&name)) {
            name = format!("{base}{suffix}");
            suffix += 1;
        }
        name
    }
}

fn check_destination(files: &dyn FileSystem, path: &Path) -> Result<(), GitError> {
    let Some(entry) = files.entry(path).map_err(io_refusal(path))? else { return Ok(()) };
    if entry.kind != FsEntryKind::Folder
        || files.list(path).map_err(io_refusal(path))?.is_some_and(|v| !v.is_empty())
    {
        return Err(GitError::refusal(vec![], format!("{} already exists", path.display())));
    }
    Ok(())
}
