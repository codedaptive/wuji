// codechi:test zut
use verbs::config::default_config;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::remove_origin;

#[test]
fn origin_is_only_supplied_for_a_request_folder_when_configured() {
    let base = Oid::parse(&"a".repeat(40)).unwrap();
    let checkout = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/feature/x".into(),
        parent: "refs/heads/main".into(),
        base: base.clone(),
        paths: vec!["src".into()],
        actor: "ann".into(),
    });
    let folder = ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Request,
        zone: "core".into(),
        request: Some("task".into()),
        base,
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    });
    for (record, origin, expected) in [
        (&checkout, Some("main"), None),
        (&folder, Some("main"), Some("refs/heads/main")),
        (&folder, None, None),
    ] {
        let mut config = default_config();
        config.origin_branch = origin.map(str::to_string);
        assert_eq!(remove_origin(record, &config), expected.map(str::to_string), "{origin:?}");
    }
}
