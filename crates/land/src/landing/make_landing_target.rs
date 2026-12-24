use crate::landing::{is_fast_forward, landing_message, LandError, LandingTarget};
use crate::squash::{check_attr_source, git_error_from_join, Squash};
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{MergeTreeOutcome, Oid, Receipts, Settled};

pub(crate) fn make_landing_target<G: ?Sized + GitRefs + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    integration: &Oid,
    squash: &Squash,
    parents: &[Oid],
    name: &str,
    receipts: &Receipts,
) -> Result<Settled<LandingTarget>, LandError> {
    if is_fast_forward(parents, integration) {
        return Ok(Settled { answer: LandingTarget::Commit(squash.commit.clone()), settled: Vec::new() });
    }
    check_attr_source(git, integration).map_err(LandError::Squash)?;
    let outcome = git.merge_tree(integration, None, integration, &squash.commit).map_err(LandError::Git)?;
    let Settled { answer: outcome, settled } = join
        .settle_receipts(integration, outcome, receipts)
        .map_err(|e| LandError::Git(git_error_from_join(e)))?;
    let tree = match outcome {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { tree, files } => {
            return Ok(Settled { answer: LandingTarget::Conflicted { tree, files }, settled })
        }
    };
    let message = landing_message(&squash.change_id, name);
    let parents = [integration.clone(), squash.commit.clone()];
    let commit = git.commit_tree(&tree, &parents, &message, None, None).map_err(LandError::Git)?;
    Ok(Settled { answer: LandingTarget::Commit(commit), settled })
}
