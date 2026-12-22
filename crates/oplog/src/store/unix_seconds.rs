use wuji_api::OplogStore;

pub(crate) fn unix_seconds(store: OplogStore<'_>) -> u64 {
    u64::try_from(store.clock.unix_nanos() / 1_000_000_000).unwrap_or(u64::MAX)
}
