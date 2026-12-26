// codechi:test zut
use verbs::report::OutValue::{Null, Text};
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::record_fields;

#[test]
fn a_checkout_has_its_branch_and_parent_and_no_zone_or_request() {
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
        (ListedRecord::Folder(request), [("zone", Text("core".into())), ("request", Text("task".into()))]),
        (ListedRecord::Folder(zone), [("zone", Text("core".into())), ("request", Null)]),
        (ListedRecord::Checkout(checkout), [("branch", Text("fix/a".into())), ("parent", Text("topic".into()))]),
    ] {
        assert_eq!(record_fields(&record), expected.map(|(name, value)| (name.to_string(), value)), "{record:?}");
    }
}
