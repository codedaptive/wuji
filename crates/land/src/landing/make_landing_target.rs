//! make_landing_target: the commit a landing moves integration to, writing the merge commit when one is needed, with
//! the merge's receipt paths settled to the side it merges onto.
//! No unit test: it runs git; is_fast_forward_tests covers its decisions and join's settle_in_tests the settling.
//! Covered by the landing_zit tests a_squash_on_origin_fast_forwards_integration_to_the_squash,
//! a_squash_behind_a_moved_origin_lands_as_a_merge_commit (parents, message, tree, the squash commit unchanged),
//! a_conflicting_squash_moves_nothing_and_writes_no_state and landing_settles_receipts_to_integration, and by the
//! squash_zit cases in would_merge_with_cases.rs and would_merge_with_settles_against_the_running_result.

use crate::landing::{is_fast_forward, landing_message, LandError, LandingTarget};
use crate::squash::{check_attr_source, git_error_from_join, Squash};
use gitio::{Git, MergeTreeOutcome, Oid};
use join::{settle_receipts, Receipts, Settled};

/// A squash whose only parent is `integration` is its own target, nothing is written and nothing settled. Otherwise
/// the squash is merged into `integration`, with `integration` as the attribute source (checked to exist first), and
/// settle_receipts takes each conflicted path `receipts` matches from `integration`'s side; `settled` names those
/// paths. The settled merge decides: clean, a commit of the merged tree with parents `[integration, squash]` and
/// the landing message naming the change ID and `zone`; conflicted, the settled conflicted tree and the files left,
/// and no commit and no ref are written (git's merge-tree and the settling still write tree objects). The squash
/// commit is never rewritten. A settle refusal is Git (git_error_from_join).
pub(crate) fn make_landing_target(
    git: &Git,
    integration: &Oid,
    squash: &Squash,
    parents: &[Oid],
    zone: &str,
    receipts: &Receipts,
) -> Result<Settled<LandingTarget>, LandError> {
    if is_fast_forward(parents, integration) {
        return Ok(Settled { answer: LandingTarget::Commit(squash.commit.clone()), settled: Vec::new() });
    }
    check_attr_source(git, integration).map_err(LandError::Squash)?;
    let outcome = git.merge_tree(integration, None, integration, &squash.commit).map_err(LandError::Git)?;
    let Settled { answer: outcome, settled } =
        settle_receipts(git, integration, outcome, receipts).map_err(|e| LandError::Git(git_error_from_join(e)))?;
    let tree = match outcome {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { tree, files } => {
            return Ok(Settled { answer: LandingTarget::Conflicted { tree, files }, settled })
        }
    };
    let message = landing_message(&squash.change_id, zone);
    let parents = [integration.clone(), squash.commit.clone()];
    let commit = git.commit_tree(&tree, &parents, &message, None, None).map_err(LandError::Git)?;
    Ok(Settled { answer: LandingTarget::Commit(commit), settled })
}
