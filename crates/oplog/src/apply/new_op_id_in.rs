use std::sync::atomic::{AtomicU64, Ordering};
use wuji_api::OplogStore;
use super::op_id_from_parts;

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn new_op_id_in(store: OplogStore<'_>) -> String {
    op_id_from_parts(store.clock.unix_nanos(), store.process.pid(), NEXT.fetch_add(1, Ordering::Relaxed))
}
