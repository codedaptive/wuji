use crate::release::plan::{StoreResult, StoreWrite};

pub(crate) fn merge_store_write(earlier: &[StoreResult], later: StoreResult) -> StoreResult {
    let earlier_stands =
        matches!(later.write, StoreWrite::NothingToWrite | StoreWrite::NotReached | StoreWrite::Stale { .. });
    match earlier.iter().find(|result| result.store == later.store && result.write == StoreWrite::Written) {
        Some(written) if earlier_stands => written.clone(),
        _ => later,
    }
}
