use verbs::context::branch_short_name;
use wuji_types::{CheckoutRecord, SnapshotTarget};

pub(crate) fn checkout_target(record: &CheckoutRecord) -> SnapshotTarget {
    SnapshotTarget::Checkout {
        branch: record.branch.clone(),
        actor: branch_short_name(&record.branch).to_string(),
    }
}
