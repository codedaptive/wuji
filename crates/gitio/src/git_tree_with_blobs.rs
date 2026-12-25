use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::blob_entry_kind::blob_entry_kind;
use crate::tree_with_paths_answer_from_vcs::tree_with_paths_answer_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Revision, TreeEntryAt, Vcs};
use std::collections::HashSet;
use std::path::Path;
use wuji_types::{GitError, Oid};

pub(crate) fn git_tree_with_blobs(git: &Git, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
    refuse_repeated_path(blobs)?;
    let entries = blobs
        .iter()
        .map(|(path, blob)| {
            Ok(TreeEntryAt {
                path: path.clone(),
                kind: blob_entry_kind(path, git_tree_entry_kind(git, base, Path::new(path))?)?,
                id: Revision(blob.as_str().to_string()),
            })
        })
        .collect::<Result<Vec<_>, GitError>>()?;
    let vcs = GitVcs::default();
    let from = vcs.tree_of_entries(&git.repo, &entries).map_err(git_error_from_vcs_error)?;
    let paths: Vec<String> = blobs.iter().map(|(path, _)| path.clone()).collect();
    let base = Revision(base.as_str().to_string());
    Ok(tree_with_paths_answer_from_vcs(vcs.tree_with_paths(&git.repo, &base, &from, &paths))?)
}

fn refuse_repeated_path(blobs: &[(String, Oid)]) -> Result<(), GitError> {
    let mut seen = HashSet::new();
    match blobs.iter().find(|(path, _)| !seen.insert(path.as_str())) {
        Some((path, _)) => Err(GitError::refusal(Vec::new(), format!("{path}: given more than once"))),
        None => Ok(()),
    }
}
