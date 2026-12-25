// codechi:test zut
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, LockName, Oid};

use super::join_lock_of;

#[test]
fn a_checkout_takes_its_parents_join_lock_and_a_folder_its_zones() {
    let base = Oid::parse(&"a".repeat(40)).expect("a valid oid");
    let folder = ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("task".to_string()),
        base: base.clone(),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    });
    let checkout = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base,
        paths: vec!["src".to_string()],
        actor: "ann".to_string(),
    });
    assert_eq!(join_lock_of("folder", &folder), Ok(LockName::Join("core".to_string())));
    assert_eq!(join_lock_of("folder", &checkout), Ok(LockName::Join("topic".to_string())));
}
