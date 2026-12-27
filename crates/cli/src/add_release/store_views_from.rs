use land::{ReleaseStore, StoreBranch, StoreResult, StoreWrite};

use super::{store_name, BranchView, ReleaseOutcome, StoreView};

pub(crate) fn store_views_from(
    stores: &[StoreResult],
    branches: &[StoreBranch],
    outcome: &land::ReleaseOutcome,
) -> Vec<StoreView> {
    stores.iter().map(|store| {
        let unreachable = matches!(
            (&store.store, outcome),
            (ReleaseStore::Remote(name), land::ReleaseOutcome::RemoteUnreachable { remote }) if name == remote
        );
        StoreView {
            store: store_name(&store.store),
            reachable: !unreachable,
            result: store_result(&store.write, unreachable),
            branches: branches.iter().filter(|branch| branch.store == store.store).map(|branch| BranchView {
                name: branch.branch.clone(),
                state: branch.state.clone(),
                id: branch.found.as_ref().map(ToString::to_string),
            }).collect(),
        }
    }).collect()
}

fn store_result(write: &StoreWrite, unreachable: bool) -> Option<ReleaseOutcome> {
    Some(match write {
        StoreWrite::Failed { .. } => ReleaseOutcome::PushFailed,
        _ if unreachable => ReleaseOutcome::RemoteUnreachable,
        StoreWrite::NotReached => return None,
        StoreWrite::Written => ReleaseOutcome::Opened,
        StoreWrite::NothingToWrite => ReleaseOutcome::AlreadyOpen,
        StoreWrite::Stale { .. } => ReleaseOutcome::KeptChanging,
        StoreWrite::Refused { .. } => ReleaseOutcome::PushRefused,
    })
}
