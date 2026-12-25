//! Git::commit_tree: write a commit object, signed when git's config says commits are signed. It asks ccvcslib's
//! question 90 (`commit_tree_signed_if_configured`) in the repository and converts the answer;
//! signed_commit_from_vcs_tests and vcs_person_tests cover the conversions.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::signed_commit_from_vcs::signed_commit_from_vcs;
use crate::vcs_person::vcs_person;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::time::SystemTime;
use wuji_types::{GitError, Oid, Person};

impl Git {
    /// Writes a commit of `tree` with `parents` in order and `message` as given, and returns its id. A None author
    /// or committer leaves that identity to git's own settings; a person with no date is recorded at the current
    /// time. No ref moves and no hook runs. Refused before git runs: a message holding NUL, and a name or email
    /// holding `<`, `>`, a line break or NUL, or a date holding a line break or NUL.
    ///
    /// The commit is signed exactly when `commit.gpgSign` is true in the config git reads in the repository, with
    /// the key, format and program that config names; gitio reads no signing key. A signing that fails is the
    /// GitError `signing_failed()` reads, and nothing referenced moves: the unsigned commit written first is left
    /// unreferenced.
    pub fn commit_tree(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        let now = SystemTime::now();
        signed_commit_from_vcs(GitVcs::default().commit_tree_signed_if_configured(
            &self.repo,
            &Revision(tree.as_str().to_string()),
            &parents.iter().map(|parent| Revision(parent.as_str().to_string())).collect::<Vec<_>>(),
            message,
            author.map(|person| vcs_person(person, now)),
            committer.map(|person| vcs_person(person, now)),
        ).map_err(git_error_from_vcs_error)?)
    }
}
