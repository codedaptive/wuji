//! hotfix_evidence_pushes: the evidence refs a hotfix's push carries with the branch.
//! No unit test: it lists local refs with git. Covered by tests/hotfix_zit: publishing.rs
//! hotfix_pushes_evidence_and_moves_both_branches_in_one_op (the bare remote holds the hotfix's record at the local id,
//! and the push intent lists its creation).

use crate::evidence::evidence_prefix;
use gitio::{Git, GitError, Oid};

/// Every local ref under evidence_prefix of `hotfix`, as (refname, id) in git's order.
pub(crate) fn hotfix_evidence_pushes(git: &Git, hotfix: &Oid) -> Result<Vec<(String, Oid)>, GitError> {
    Ok(git.list_refs(&evidence_prefix(hotfix))?.into_iter().map(|(oid, refname)| (refname, oid)).collect())
}
