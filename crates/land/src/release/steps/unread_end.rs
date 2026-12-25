use super::{merge_store_write, read_branches, stopped_end, untouched_stores, ReleaseRun, RunEnd, SettledCopy};
use crate::release::plan::{LineRead, ReleaseOutcome};

pub(crate) fn unread_end(
    run: &mut ReleaseRun,
    outcome: ReleaseOutcome,
    last: Option<&LineRead>,
    settled: &[SettledCopy],
) -> RunEnd {
    run.stores = untouched_stores(&run.remotes, last)
        .into_iter()
        .map(|store| merge_store_write(&run.stores, store))
        .collect();
    let branches = last.map_or_else(Vec::new, |read| read_branches(&run.roles, read, settled));
    stopped_end(run, outcome, branches)
}
