use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::path_from_repo::path_from_repo;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::fs;
use std::path::Path;
use wuji_types::{GitError, Oid};

pub(crate) fn git_worktree_add(git: &Git, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
    let into = path_from_repo(&git.repo, path);
    if let Some(parent) = into.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            GitError::refusal(Vec::new(), format!("cannot make folder {}: {error}", parent.display()))
        })?;
    }
    let set_aside = is_empty_folder(&into) && fs::remove_dir(&into).is_ok();
    let added = GitVcs::default().make_empty_working_copy(
        &git.repo,
        &into,
        &Revision(commit.as_str().to_string()),
        branch.map(|name| format!("refs/heads/{name}")).as_deref(),
    );
    if added.is_err() && set_aside {
        let _ = fs::create_dir(&into);
    }
    added.map_err(git_error_from_vcs_error)
}

fn is_empty_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_dir())
        && fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
}
