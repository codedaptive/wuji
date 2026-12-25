// codechi:test zut

use std::path::PathBuf;

use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, ListedRecord, Oid};

use super::{folder_record_of, FolderContext};

fn base() -> Oid {
    Oid::parse(&"a".repeat(40)).expect("a valid oid")
}

fn folder(kind: FolderKind, request: Option<&str>) -> FolderRecord {
    FolderRecord {
        kind,
        zone: "core".to_string(),
        request: request.map(str::to_string),
        base: base(),
        work_order_paths: vec!["src".to_string()],
        needed_paths: Vec::new(),
        parent: None,
    }
}

fn checkout() -> CheckoutRecord {
    CheckoutRecord {
        branch: "refs/heads/topic".to_string(),
        parent: "refs/heads/main".to_string(),
        base: base(),
        paths: vec!["src".to_string()],
        actor: "agent-a".to_string(),
    }
}

#[test]
fn a_folder_answers_its_record_and_a_checkout_is_refused_naming_its_path() {
    let zone = folder(FolderKind::Zone, None);
    let request = folder(FolderKind::Request, Some("fix-1"));
    let attempt = folder(FolderKind::Attempt(2), Some("fix-1"));
    let rows = [
        ("zone", ListedRecord::Folder(zone.clone()), Some(zone)),
        ("request", ListedRecord::Folder(request.clone()), Some(request)),
        ("attempt", ListedRecord::Folder(attempt.clone()), Some(attempt)),
        ("checkout", ListedRecord::Checkout(checkout()), None),
    ];
    for (name, record, expected) in rows {
        let context = FolderContext {
            toplevel: PathBuf::from("/w/topic"),
            git_dir: PathBuf::from("/r/.git/worktrees/topic"),
            common: PathBuf::from("/r/.git"),
            record,
        };
        match (folder_record_of(&context), expected) {
            (Ok(record), Some(want)) => assert_eq!(record, &want, "{name}"),
            (Err(FolderError::CheckoutFolder { path }), None) => assert_eq!(path, PathBuf::from("/w/topic"), "{name}"),
            (answer, _) => panic!("{name}: {answer:?}"),
        }
    }
}
