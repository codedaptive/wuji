// codechi:test zut
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::record_name;

#[test]
fn a_checkout_is_named_by_its_branch_and_a_folder_by_its_zone_and_request() {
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
    for (record, name) in [
        (ListedRecord::Folder(request), "core/task"),
        (ListedRecord::Folder(zone), "core"),
        (ListedRecord::Checkout(checkout), "fix/a"),
    ] {
        assert_eq!(record_name(&record), name, "{record:?}");
    }
}
