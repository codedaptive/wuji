//! Git::rev_list: the commits between two commits, oldest first. It asks ccvcslib's question 40 (`commits_between`)
//! in the repository and converts each revision to an Oid. land's tests/squash_zit/squash_cases.rs
//! (a_squash_keeps_origins_newer_change_and_adds_only_the_zones) reaches it through squash.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid};

impl Git {
    /// The commits reachable from `tip` and not from `base`, every parent before its children; empty when `base`
    /// is `tip` or already holds `tip`. An unknown commit is git's own error, with its exit code.
    pub fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        GitVcs::default()
            .commits_between(&self.repo, &Revision(base.as_str().to_string()), &Revision(tip.as_str().to_string()))
            .map_err(git_error_from_vcs_error)?
            .into_iter()
            .map(oid_from_revision)
            .collect()
    }
}
