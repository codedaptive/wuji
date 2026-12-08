//! evidence_pushes: the evidence refs a push of the remote's origin branch carries with the branch, publish's (the
//! batch tip and each member's squash) and a hotfix's (the hotfix).
//! No unit test: it lists local refs with git. Covered by the publish_zit test evidence.rs
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them (the bare remote holds the tip's and the
//! squash's records at the local ids), by every publish_zit test that pushes with no records (none listed), and by
//! tests/hotfix_zit/publishing.rs hotfix_pushes_evidence_and_moves_both_branches_in_one_op (the hotfix's record).

use crate::evidence::evidence_prefix;
use gitio::{Git, GitError, Oid};

/// Every local ref under evidence_prefix of each of `commits` in the order given, as (refname, id) in git's order
/// within each prefix. A ref already listed (a fast-forward's tip is its squash) is listed once.
pub(crate) fn evidence_pushes<'a>(
    git: &Git,
    commits: impl IntoIterator<Item = &'a Oid>,
) -> Result<Vec<(String, Oid)>, GitError> {
    let mut pushes: Vec<(String, Oid)> = Vec::new();
    for commit in commits {
        for (oid, refname) in git.list_refs(&evidence_prefix(commit))? {
            if !pushes.iter().any(|(listed, _)| *listed == refname) {
                pushes.push((refname, oid));
            }
        }
    }
    Ok(pushes)
}
