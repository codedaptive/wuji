use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Revision, RevisionEntryKind, TreeEntryAt, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_tree_of_files(git: &Git, files: &[(String, Oid)]) -> Result<Oid, GitError> {
    let entry = |(path, blob): &(String, Oid)| TreeEntryAt {
        path: path.clone(),
        kind: RevisionEntryKind::File,
        id: Revision(blob.as_str().to_string()),
    };
    oid_from_revision(
        GitVcs::default()
            .tree_of_entries(&git.repo, &files.iter().map(entry).collect::<Vec<_>>())
            .map_err(git_error_from_vcs_error)?,
    )
}
