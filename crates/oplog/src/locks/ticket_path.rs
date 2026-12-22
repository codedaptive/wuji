use std::path::{Path, PathBuf};

use super::order::Order;

pub(super) fn ticket_path(lock: &Path, (number, nonce): Order) -> PathBuf {
    lock.with_added_extension(format!("wait-{number}-{nonce:032x}"))
}
