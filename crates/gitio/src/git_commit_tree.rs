use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::signed_commit_from_vcs::signed_commit_from_vcs;
use crate::vcs_person::vcs_person;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::time::SystemTime;
use wuji_types::{GitError, Oid, Person};

pub(crate) fn git_commit_tree(
    git: &Git,
    tree: &Oid,
    parents: &[Oid],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<Oid, GitError> {
    let now = SystemTime::now();
    signed_commit_from_vcs(GitVcs::default().commit_tree_signed_if_configured(
        &git.repo,
        &Revision(tree.as_str().to_string()),
        &parents.iter().map(|parent| Revision(parent.as_str().to_string())).collect::<Vec<_>>(),
        message,
        author.map(|person| vcs_person(person, now)),
        committer.map(|person| vcs_person(person, now)),
    ).map_err(git_error_from_vcs_error)?)
}
