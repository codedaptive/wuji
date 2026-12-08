//! own_commits: a request's own commits, and which of them absorb may rewrite. No unit test: it runs git; the absorb
//! ZITs in crates/join/tests/absorb/main.rs cover it: absorb_does_not_fold_into_commits_already_in_zone (commits the
//! zone holds are kept apart from the rewritable ones) and absorb_refuses_an_own_merge_without_moving_refs_or_logging
//! (Merge).

use super::OwnSelection;
use gitio::{Git, GitError, Oid};

/// The own commits are first_parent_list(`base`, `t`): T's first-parent line back to `base`, oldest first. Those
/// `zone_tip` holds (is_ancestor) are kept as they are; the rest are rewritable. The first rewritable commit with
/// more than one parent answers Merge, and no commit after it is read.
pub(crate) fn own_commits(git: &Git, base: &Oid, t: &Oid, zone_tip: &Oid) -> Result<OwnSelection, GitError> {
    let all = git.first_parent_list(base, t)?;
    let mut rewritable = Vec::new();
    for commit in &all {
        if git.is_ancestor(commit, zone_tip)? {
            continue;
        }
        if git.commit_info(commit)?.parents.len() > 1 {
            return Ok(OwnSelection::Merge(commit.clone()));
        }
        rewritable.push(commit.clone());
    }
    Ok(OwnSelection::Commits { all, rewritable })
}
