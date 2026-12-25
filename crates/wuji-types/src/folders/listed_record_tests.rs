// codechi:test zut
use std::path::PathBuf;

use crate::Oid;
use super::{CheckoutRecord, FolderDisk, FolderKind, FolderRecord, ListedRecord, SkipKind, SkippedFolder};

fn folder() -> FolderRecord {
    FolderRecord {
        kind: FolderKind::Request,
        zone: "gitio".to_string(),
        request: Some("fix-a".to_string()),
        base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
        work_order_paths: vec!["crates/gitio".to_string()],
        needed_paths: vec!["docs".to_string()],
        parent: Some("refs/heads/main".to_string()),
    }
}

fn checkout() -> CheckoutRecord {
    CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/main".to_string(),
        base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
        paths: vec!["crates/a".to_string(), "docs".to_string()],
        actor: "fix-a".to_string(),
    }
}

#[test]
fn listed_record_holds_a_folder_or_a_checkout_record() {
    let rows = [("folder", ListedRecord::Folder(folder())), ("checkout", ListedRecord::Checkout(checkout()))];
    for (name, record) in rows {
        match (name, record) {
            ("folder", ListedRecord::Folder(record)) => {
                assert_eq!(record.kind, FolderKind::Request);
                assert_eq!(record.zone, "gitio");
                assert_eq!(record.request.as_deref(), Some("fix-a"));
                assert_eq!(record.base.as_str(), "489d82745705a031306253da29bdad7aee19d2e5");
                assert_eq!(record.work_order_paths, ["crates/gitio"]);
                assert_eq!(record.needed_paths, ["docs"]);
                assert_eq!(record.parent.as_deref(), Some("refs/heads/main"));
            }
            ("checkout", ListedRecord::Checkout(record)) => {
                assert_eq!(record.branch, "refs/heads/fix-a");
                assert_eq!(record.parent, "refs/heads/main");
                assert_eq!(record.base.as_str(), "489d82745705a031306253da29bdad7aee19d2e5");
                assert_eq!(record.paths, ["crates/a", "docs"]);
                assert_eq!(record.actor, "fix-a");
            }
            (name, record) => panic!("{name} has unexpected record {record:?}"),
        }
    }
}

#[test]
fn listed_record_is_equal_only_when_variant_and_record_match() {
    let rows = [
        ("same folder", ListedRecord::Folder(folder()), ListedRecord::Folder(folder()), true),
        ("different variant", ListedRecord::Folder(folder()), ListedRecord::Checkout(checkout()), false),
        (
            "different checkout field",
            ListedRecord::Checkout(checkout()),
            ListedRecord::Checkout(CheckoutRecord { actor: "fix-b".to_string(), ..checkout() }),
            false,
        ),
    ];
    for (name, left, right, expected) in rows {
        assert_eq!(left == right, expected, "{name}");
    }
}

#[test]
fn folder_disk_and_skipped_folder_hold_a_listed_record() {
    let rows = [
        ("folder", ListedRecord::Folder(folder())),
        ("checkout", ListedRecord::Checkout(checkout())),
    ];
    for (name, record) in rows {
        let disk = FolderDisk {
            path: PathBuf::from("/wt/fix-a"),
            record: record.clone(),
            volume: Some(1),
            files_bytes: 2,
            build_bytes: 3,
            newest: Some(4),
        };
        let skipped = SkippedFolder {
            path: PathBuf::from("/wt/fix-a"),
            record: record.clone(),
            kind: SkipKind::Unreadable { why: "denied".to_string() },
        };
        assert_eq!(disk.record, record, "disk {name}");
        assert_eq!(skipped.record, record, "skipped {name}");
    }
}
