// codechi:test zut
use crate::folder_head::FolderHead::{Branch, Detached};
use std::collections::BTreeMap;
use wuji_types::Oid;

#[test]
fn folder_head_pair() {
    let id = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    let refs = BTreeMap::from([("refs/heads/main".into(), id.clone())]);
    for (head, expected) in [
        (Branch("refs/heads/main".into()), (Some("refs/heads/main".into()), Some(id.clone()))),
        (Branch("refs/heads/new".into()), (Some("refs/heads/new".into()), None)),
        (Detached(zero), (None, None)),
        (Detached(id.clone()), (None, Some(id))),
    ] {
        assert_eq!(crate::folder_head_pair::folder_head_pair(&head, &refs), expected, "{head:?}");
    }
}
