// codechi:test zut
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid, SnapshotTarget};

use super::listed_snapshot_target;

#[test]
fn a_checkout_is_snapshotted_by_its_branch_and_a_zone_folder_not_at_all() {
    let base = Oid::parse(&"e".repeat(40)).expect("a valid oid");
    let request = FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("task".to_string()),
        base: base.clone(),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    };
    let zone = FolderRecord { kind: FolderKind::Zone, request: None, ..request.clone() };
    let checkout = CheckoutRecord {
        branch: "refs/heads/fix/a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base,
        paths: vec!["src".to_string()],
        actor: "maker".to_string(),
    };
    for (record, expected) in [
        (
            ListedRecord::Folder(request),
            Some(SnapshotTarget::Request {
                zone: "core".to_string(),
                request: "task".to_string(),
                attempt: None,
                actor: "ann".to_string(),
            }),
        ),
        (ListedRecord::Folder(zone), None),
        (
            ListedRecord::Checkout(checkout),
            Some(SnapshotTarget::Checkout { branch: "refs/heads/fix/a".to_string(), actor: "ann".to_string() }),
        ),
    ] {
        assert_eq!(listed_snapshot_target(&record, "ann"), expected, "{record:?}");
    }
}
