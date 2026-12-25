use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::hooked_commit_outcome_from_vcs::hooked_commit_outcome_from_vcs;
use crate::peeled_tree::peeled_tree;
use crate::vcs_person::vcs_person;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::time::SystemTime;
use wuji_types::{GitError, HookedCommitOutcome, Oid, Person};

pub(crate) fn git_commit_with_hooks(
    git: &Git,
    tree: &Oid,
    parents: &[Oid],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<HookedCommitOutcome, GitError> {
    let now = SystemTime::now();
    let vcs = GitVcs::default();
    let id = Revision(tree.as_str().to_string());
    hooked_commit_outcome_from_vcs(vcs.commit_with_hooks_signed_if_configured(
        &git.repo,
        &peeled_tree(vcs.tree_with_paths(&git.repo, &id, &id, &[]))?,
        &parents.iter().map(|parent| Revision(parent.as_str().to_string())).collect::<Vec<_>>(),
        message,
        author.map(|person| vcs_person(person, now)),
        committer.map(|person| vcs_person(person, now)),
    ).map_err(git_error_from_vcs_error)?)
}
