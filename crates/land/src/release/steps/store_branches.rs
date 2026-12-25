use wuji_types::Oid;

use super::SettledCopy;
use crate::release::plan::{BranchState, CopyVerdict, JudgedCopy, JudgedStore, StoreBranch};

pub(crate) fn store_branches(judged: &[JudgedStore], settled: &[SettledCopy], missing: &[Oid]) -> Vec<StoreBranch> {
    judged
        .iter()
        .flat_map(|store| {
            store.copies.iter().map(move |copy| {
                let after = settled.iter().find(|done| done.store == store.store && done.branch == copy.branch);
                let (state, found) = match after {
                    Some(done) => (done.state.clone(), Some(done.id.clone())),
                    None => (judged_state(copy, missing), copy.found.clone()),
                };
                StoreBranch {
                    store: store.store.clone(),
                    role: copy.role.clone(),
                    branch: copy.branch.clone(),
                    state,
                    found,
                }
            })
        })
        .collect()
}

fn judged_state(copy: &JudgedCopy, missing: &[Oid]) -> BranchState {
    if copy.found.as_ref().is_some_and(|id| missing.contains(id)) {
        return BranchState::Unknown;
    }
    match copy.verdict {
        CopyVerdict::Create => BranchState::Absent,
        CopyVerdict::Present => BranchState::Present,
        CopyVerdict::Stale => BranchState::Stale,
        CopyVerdict::Divergent => BranchState::Divergent,
        CopyVerdict::Unknown => BranchState::Unknown,
    }
}
