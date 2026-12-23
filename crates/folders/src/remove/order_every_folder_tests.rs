// codechi:test rit
//! order_every_folder: attempts, then requests, then zones, each kind kept in the order it came in.

use wuji_types::Oid;

use super::order_every_folder::order_every_folder;
use crate::record::{FolderKind, FolderRecord};

fn record(kind: FolderKind) -> FolderRecord {
    FolderRecord {
        kind,
        zone: "red".to_string(),
        request: None,
        base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        work_order_paths: vec![],
        needed_paths: vec![],
        parent: None,
    }
}

type Row = (&'static str, Vec<(&'static str, FolderKind)>, Vec<&'static str>);

#[test]
fn orders_attempts_then_requests_then_zones_keeping_list_order() {
    let cases: Vec<Row> = vec![
        ("empty", vec![], vec![]),
        (
            "mixed kinds",
            vec![
                ("zone-a", FolderKind::Zone),
                ("req-a", FolderKind::Request),
                ("try-2", FolderKind::Attempt(2)),
                ("zone-b", FolderKind::Zone),
                ("req-b", FolderKind::Request),
                ("try-1", FolderKind::Attempt(1)),
            ],
            vec!["try-2", "try-1", "req-a", "req-b", "zone-a", "zone-b"],
        ),
        (
            "already ordered",
            vec![("try-1", FolderKind::Attempt(1)), ("req-a", FolderKind::Request), ("zone-a", FolderKind::Zone)],
            vec!["try-1", "req-a", "zone-a"],
        ),
    ];
    for (name, rows, expected) in cases {
        let ordered = order_every_folder(rows.into_iter().map(|(label, kind)| (label, record(kind))).collect());
        assert_eq!(ordered.iter().map(|(label, _)| *label).collect::<Vec<_>>(), expected, "{name}");
    }
}
