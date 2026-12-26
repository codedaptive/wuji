// codechi:test zut
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, LockName, Oid};

use super::own_lock_of;

#[test]
fn only_a_checkout_has_its_own_branch_lock() {
    let base = Oid::parse(&"a".repeat(40)).unwrap();
    let rows = [
        (ListedRecord::Folder(FolderRecord {
            kind: FolderKind::Request,
            zone: "core".into(),
            request: Some("task".into()),
            base: base.clone(),
            work_order_paths: Vec::new(),
            needed_paths: Vec::new(),
            parent: None,
        }), None),
        (ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/feature/x".into(),
            parent: "refs/heads/main".into(),
            base,
            paths: vec!["src".into()],
            actor: "ann".into(),
        }), Some(LockName::Join("feature_x".into()))),
    ];
    for (record, expected) in rows {
        assert_eq!(own_lock_of(&record), expected);
    }
}
