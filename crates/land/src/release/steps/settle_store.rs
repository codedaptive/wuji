use super::SettledCopy;
use crate::release::plan::{BranchState, JudgedStore};

pub(crate) fn settle_store(store: &JudgedStore, settled: &mut Vec<SettledCopy>, state: impl Fn(&str) -> BranchState) {
    for copy in store.copies.iter().filter(|copy| copy.found.is_none()) {
        settled.push(SettledCopy {
            store: store.store.clone(),
            branch: copy.branch.clone(),
            state: state(&format!("refs/heads/{}", copy.branch)),
            id: copy.reference.clone(),
        });
    }
}
