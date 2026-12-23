// codechi:test zut

use wuji_types::Oid;

use super::{head_refs_for, HeadRefs};
use crate::make::FolderError;
use crate::record::{FolderKind, FolderRecord};

#[test]
fn head_refs_for_zone_request_and_refused_name() {
    for (kind, request, expected) in [
        (FolderKind::Zone, "", Some("")),
        (FolderKind::Request, "r1", Some("refs/heads/req/folders/r1")),
        (FolderKind::Request, "bad/name", None),
    ] {
        let record = FolderRecord {
            kind,
            zone: "folders".into(),
            request: (kind == FolderKind::Request).then(|| request.into()),
            base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
            work_order_paths: vec![],
            needed_paths: vec![],
            parent: None,
        };
        let result = head_refs_for(&record, request);
        match expected {
            Some(name) => assert_eq!(result.unwrap(), HeadRefs {
                expected: name.into(),
                zone_short: "zone/folders".into(),
                zone_ref: "refs/heads/zone/folders".into(),
            }, "{kind:?} {request}"),
            None => assert!(matches!(result, Err(FolderError::Plan(_))), "{request}"),
        }
    }
}
