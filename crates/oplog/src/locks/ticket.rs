use std::path::PathBuf;

use super::order::Order;

pub(super) struct Ticket {
    pub(super) lock: PathBuf,
    pub(super) order: Order,
}
