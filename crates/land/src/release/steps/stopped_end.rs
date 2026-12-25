use super::{ReleaseRun, RunEnd};
use crate::release::plan::{PinnedNext, ReleaseOutcome, RunEnding, StoreBranch};

pub(crate) fn stopped_end(run: &ReleaseRun, outcome: ReleaseOutcome, branches: Vec<StoreBranch>) -> RunEnd {
    let next = match (&run.version, &run.policy_commit, run.starts.is_empty()) {
        (Some(version), Some(policy_at), false) => Some(PinnedNext {
            version: version.clone(),
            from: run.starts.clone(),
            policy_at: policy_at.clone(),
        }),
        _ => None,
    };
    let ending = match (run.dry_run, run.records) {
        (true, _) => RunEnding::DryRun,
        (false, 0) => RunEnding::Refused,
        (false, _) => RunEnding::Stopped,
    };
    RunEnd { outcome, ending, finishes: None, branches, next }
}
