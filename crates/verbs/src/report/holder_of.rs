use wuji_types::SnapshotTarget;

use super::Holder;

impl Holder {
    pub fn of(target: &SnapshotTarget) -> Holder {
        match target {
            SnapshotTarget::Request { .. } => Holder::Request,
            SnapshotTarget::Checkout { .. } => Holder::Checkout,
        }
    }
}
