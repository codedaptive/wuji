use super::{store_branches, ReleaseRun, RunEnd, SettledCopy};
use crate::release::plan::{BranchState, JudgedStore, ReleaseOutcome, RunEnding};

pub(crate) fn open_end(
    run: &ReleaseRun,
    judged: &[JudgedStore],
    settled: &[SettledCopy],
    finishes: Option<String>,
) -> RunEnd {
    let (outcome, ending, finishes) = if run.dry_run {
        (ReleaseOutcome::DryRun, RunEnding::DryRun, None)
    } else if settled.iter().any(|copy| copy.state == BranchState::Created) {
        (ReleaseOutcome::Opened, RunEnding::Opened, None)
    } else {
        (ReleaseOutcome::AlreadyOpen, RunEnding::AlreadyOpen, finishes)
    };
    RunEnd {
        outcome,
        ending,
        finishes,
        branches: store_branches(judged, settled, &run.missing),
        next: None,
    }
}
