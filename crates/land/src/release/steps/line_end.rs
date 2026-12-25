use super::{
    merge_store_write, open_end, read_branches, stopped_end, store_branches, untouched_stores, ReleaseRun, RunEnd,
    SettledCopy, SettledLine,
};
use crate::release::plan::{LineDecision, LineRead, ReleaseOutcome};

pub(crate) fn line_end(
    run: &mut ReleaseRun,
    decision: LineDecision,
    read: &LineRead,
    line: &SettledLine,
    settled: &[SettledCopy],
) -> RunEnd {
    let first = run.records == 0;
    run.stores = untouched_stores(&run.remotes, Some(read))
        .into_iter()
        .map(|store| merge_store_write(&run.stores, store))
        .collect();
    let (outcome, branches) = match decision {
        LineDecision::Write { judged, starts } => {
            run.starts = starts;
            return open_end(run, &judged, settled, None);
        }
        LineDecision::AlreadyOpen { judged, starts, finishes } => {
            if first {
                run.starts = starts;
            }
            return open_end(run, &judged, settled, finishes);
        }
        LineDecision::PartlyOpen { pinned, judged } => {
            run.starts = pinned;
            let mut end =
                stopped_end(run, ReleaseOutcome::LinePartlyOpen, store_branches(&judged, settled, &run.missing));
            if let (Some(next), Some(plan)) = (end.next.as_mut(), &line.plan) {
                next.policy_at = plan.policy_commit.clone();
            }
            return end;
        }
        LineDecision::NoTag => (
            ReleaseOutcome::NoTagForVersion { version: line.version.clone() },
            read_branches(&run.roles, read, settled),
        ),
        LineDecision::PinConflict { branch, pinned, found, starts, judged } => {
            if first {
                run.starts = starts;
            }
            (ReleaseOutcome::PinConflict { branch, pinned, found }, store_branches(&judged, settled, &run.missing))
        }
        LineDecision::CopyConflict { store, branch, planned, found, starts, judged } => {
            if first {
                run.starts = starts;
            }
            (
                ReleaseOutcome::CopyConflict { store, branch, planned, found },
                store_branches(&judged, settled, &run.missing),
            )
        }
    };
    stopped_end(run, outcome, branches)
}
