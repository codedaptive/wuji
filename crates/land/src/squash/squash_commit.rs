use crate::squash::{
    check_attr_source, commit_squash, git_error_from_join, read_prior_squash, request_commits, squash_ref,
    squash_requests, HookedCommitSquashError, SquashAnswer, SquashError, SquashInputs, SquashStep,
};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{MergeTreeOutcome, Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub(crate) fn squash_commit<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    zone: &str,
    origin: &Oid,
    source: Oid,
    base: &Oid,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashStep>, HookedCommitSquashError> {
    if &source == base {
        let answer = SquashStep::Answered(SquashAnswer::Nothing { source });
        return Ok(Settled { answer, settled: Vec::new() });
    }
    check_attr_source(git, origin)?;
    let outcome = git.merge_tree(origin, Some(base), origin, &source).map_err(SquashError::Git)?;
    let Settled { answer: outcome, settled } =
        join.settle_receipts(origin, outcome, receipts).map_err(|e| SquashError::Git(git_error_from_join(e)))?;
    let tree = match outcome {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { files, .. } => {
            let answer = SquashStep::Answered(SquashAnswer::Conflicted { files });
            return Ok(Settled { answer, settled });
        }
    };
    let groups = squash_requests(&request_commits(git, base, &source)?);
    let refname = squash_ref(zone);
    let prior = read_prior_squash(git, &refname, origin)?;
    let inputs = SquashInputs { tree, origin, zone, refname, prior, groups, source, message, request: None };
    Ok(Settled { answer: commit_squash(git, log, inputs)?, settled })
}
