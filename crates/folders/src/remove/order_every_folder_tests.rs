// codechi:test rit

use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, Oid};

use super::order_every_folder::order_every_folder;
use super::ListedRecord;

fn record(kind: FolderKind) -> ListedRecord {
    ListedRecord::Folder(FolderRecord {
        kind,
        zone: "red".to_string(),
        request: None,
        base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        work_order_paths: vec![],
        needed_paths: vec![],
        parent: None,
    })
}

fn checkout() -> ListedRecord {
    ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/topic".into(),
        parent: "refs/heads/main".into(),
        base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        paths: vec!["src".into()],
        actor: "writer".into(),
    })
}

type Row = (&'static str, Vec<(&'static str, ListedRecord)>, Vec<&'static str>);

#[test]
fn orders_attempts_then_requests_then_zones_keeping_list_order() {
    let cases: Vec<Row> = vec![
        ("empty", vec![], vec![]),
        (
            "mixed kinds",
            vec![
                ("zone-a", record(FolderKind::Zone)),
                ("req-a", record(FolderKind::Request)),
                ("try-2", record(FolderKind::Attempt(2))),
                ("zone-b", record(FolderKind::Zone)),
                ("req-b", record(FolderKind::Request)),
                ("try-1", record(FolderKind::Attempt(1))),
            ],
            vec!["try-2", "try-1", "req-a", "req-b", "zone-a", "zone-b"],
        ),
        (
            "checkout keeps its place among attempts",
            vec![
                ("req-a", record(FolderKind::Request)),
                ("try-2", record(FolderKind::Attempt(2))),
                ("topic", checkout()),
                ("try-1", record(FolderKind::Attempt(1))),
            ],
            vec!["try-2", "topic", "try-1", "req-a"],
        ),
        (
            "already ordered",
            vec![
                ("try-1", record(FolderKind::Attempt(1))),
                ("req-a", record(FolderKind::Request)),
                ("zone-a", record(FolderKind::Zone)),
            ],
            vec!["try-1", "req-a", "zone-a"],
        ),
    ];
    for (name, rows, expected) in cases {
        let ordered = order_every_folder(rows);
        assert_eq!(ordered.iter().map(|(label, _)| *label).collect::<Vec<_>>(), expected, "{name}");
    }
}
