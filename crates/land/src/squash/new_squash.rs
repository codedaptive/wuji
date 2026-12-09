//! NewSquash: a squash commit made through the hooks and not yet on any ref, as squash_commit makes it and
//! record_squash puts it on its ref. A plain struct with no behaviour, so no unit test;
//! squash_with_commit_hooks_settling carries it, covered in a throwaway repository by tests/squash_zit/squash_cases.rs,
//! message_cases.rs, commit_hook_cases.rs, resquash.rs and tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::Squash;
use gitio::Oid;

/// The squash ref, the commit at it that the squash would replace (None: the ref is absent), and the squash, its
/// `commit` the hooked squash commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewSquash {
    pub(crate) refname: String,
    pub(crate) prior: Option<Oid>,
    pub(crate) squash: Squash,
}
