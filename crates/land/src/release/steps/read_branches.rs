use super::SettledCopy;
use crate::release::plan::{BranchState, LineRead, LineRole, StoreBranch};

pub(crate) fn read_branches(roles: &[LineRole], read: &LineRead, settled: &[SettledCopy]) -> Vec<StoreBranch> {
    read.stores
        .iter()
        .flat_map(|store| {
            roles.iter().zip(&store.ids).map(move |(role, id)| {
                let after = settled.iter().find(|done| done.store == store.store && done.branch == role.branch);
                let (state, found) = match (after, id) {
                    (Some(done), _) => (done.state.clone(), Some(done.id.clone())),
                    (None, Some(id)) => (BranchState::Present, Some(id.clone())),
                    (None, None) => (BranchState::Absent, None),
                };
                StoreBranch {
                    store: store.store.clone(),
                    role: role.role.clone(),
                    branch: role.branch.clone(),
                    state,
                    found,
                }
            })
        })
        .collect()
}
