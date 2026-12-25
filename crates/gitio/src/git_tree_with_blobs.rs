//! Git::tree_with_blobs: a tree with some files' contents replaced. It reads each path's kind with tree_entry_kind,
//! chooses the kind to write with blob_entry_kind, asks ccvcslib's question 77 (`tree_of_entries`) for a tree of the
//! new blobs, then question 59 (`tree_with_paths`) for the base with those paths taken from it. It only asks git
//! beyond blob_entry_kind (blob_entry_kind_tests.rs) and its repeated-path check, so it has no unit tests; its
//! integration test (tests/typed/tree_with_blobs.rs) reaches it.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::blob_entry_kind::blob_entry_kind;
use crate::tree_with_paths_answer_from_vcs::tree_with_paths_answer_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Revision, TreeEntryAt, Vcs};
use std::collections::HashSet;
use std::path::Path;
use wuji_types::{GitError, Oid};

impl Git {
    /// `base`'s tree (a tree or commit id) with each path's entry pointing at its blob, keeping the kind `base` holds
    /// there, a file or an executable file; every other entry is unchanged. Refused before anything is written, a
    /// GitError with no exit code naming the path: a path given twice, a path `base` lacks, or one it holds as a link,
    /// a folder or a nested repository. No paths is `base`'s tree. A blob the store lacks is a GitError with git's
    /// message and exit code. Writes objects only, on temporary indexes: no ref moves, and the folder's own index and
    /// files are untouched.
    pub fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        refuse_repeated_path(blobs)?;
        let entries = blobs
            .iter()
            .map(|(path, blob)| {
                Ok(TreeEntryAt {
                    path: path.clone(),
                    kind: blob_entry_kind(path, self.tree_entry_kind(base, Path::new(path))?)?,
                    id: Revision(blob.as_str().to_string()),
                })
            })
            .collect::<Result<Vec<_>, GitError>>()?;
        let vcs = GitVcs::default();
        let from = vcs.tree_of_entries(&self.repo, &entries).map_err(git_error_from_vcs_error)?;
        let paths: Vec<String> = blobs.iter().map(|(path, _)| path.clone()).collect();
        let base = Revision(base.as_str().to_string());
        Ok(tree_with_paths_answer_from_vcs(vcs.tree_with_paths(&self.repo, &base, &from, &paths))?)
    }
}

/// The first path given a second time, refused by name: question 59 would take it without complaint.
fn refuse_repeated_path(blobs: &[(String, Oid)]) -> Result<(), GitError> {
    let mut seen = HashSet::new();
    match blobs.iter().find(|(path, _)| !seen.insert(path.as_str())) {
        Some((path, _)) => Err(GitError::refusal(Vec::new(), format!("{path}: given more than once"))),
        None => Ok(()),
    }
}
