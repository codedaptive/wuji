use crate::release::plan::{LineRead, ReleaseStore, StoreResult, StoreWrite};

pub(crate) fn untouched_stores(remotes: &[String], read: Option<&LineRead>) -> Vec<StoreResult> {
    std::iter::once(ReleaseStore::Local)
        .chain(remotes.iter().cloned().map(ReleaseStore::Remote))
        .enumerate()
        .map(|(i, store)| {
            let write = match read {
                Some(line) if line.stores[i].ids.iter().all(Option::is_some) => StoreWrite::NothingToWrite,
                _ => StoreWrite::NotReached,
            };
            StoreResult { store, write, guarded: Vec::new() }
        })
        .collect()
}
