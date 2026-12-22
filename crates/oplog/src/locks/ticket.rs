use std::path::PathBuf;

use super::order::Order;

pub(super) struct Ticket<'a> {
    pub(super) files: &'a dyn wuji_api::LockFiles,
    pub(super) lock: PathBuf,
    pub(super) order: Order,
}
