use wuji_types::{ListedRecord, SnapshotTarget};

use crate::save::snapshot_target_for;

pub(crate) fn listed_snapshot_target(record: &ListedRecord, actor: &str) -> Option<SnapshotTarget> {
    match record {
        ListedRecord::Folder(record) => snapshot_target_for(record, actor),
        ListedRecord::Checkout(record) => {
            Some(SnapshotTarget::Checkout { branch: record.branch.clone(), actor: actor.to_string() })
        }
    }
}
