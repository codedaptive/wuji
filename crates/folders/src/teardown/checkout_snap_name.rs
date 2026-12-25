use wuji_types::{snapshot_ref_name, CheckoutRecord, FolderError, PlanError, SnapshotTarget};

pub(crate) fn checkout_snap_name(record: &CheckoutRecord) -> Result<String, FolderError> {
    let target = SnapshotTarget::Checkout { branch: record.branch.clone(), actor: record.actor.clone() };
    snapshot_ref_name(&target).map_err(|error| FolderError::Plan(PlanError { reason: error.to_string() }))
}
