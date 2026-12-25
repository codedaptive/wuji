// codechi:test zut
use std::path::Path;

use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, ListedRecord, Oid, Worktree};

use super::zone_folders::zone_folders;

fn base() -> Oid {
    Oid::parse(&"a".repeat(40)).unwrap()
}

fn zone() -> (Worktree, ListedRecord) {
    let record = FolderRecord {
        kind: FolderKind::Zone,
        zone: "red".into(),
        request: None,
        base: base(),
        work_order_paths: vec![],
        needed_paths: vec![],
        parent: None,
    };
    (Worktree { path: "/w/zone".into(), ..Worktree::default() }, ListedRecord::Folder(record))
}

fn checkout(branch: &str) -> (Worktree, ListedRecord) {
    let record = CheckoutRecord {
        branch: branch.into(),
        parent: "refs/heads/main".into(),
        base: base(),
        paths: vec!["src".into()],
        actor: "writer".into(),
    };
    (Worktree { path: "/w/checkout".into(), ..Worktree::default() }, ListedRecord::Checkout(record))
}

#[test]
fn zone_folders_passes_over_a_checkout_unless_it_is_on_the_zone_branch() {
    for (case, branch, refused) in [
        ("another branch", "refs/heads/topic", false),
        ("another zone's branch", "refs/heads/zone/redder", false),
        ("the zone's branch", "refs/heads/zone/red", true),
    ] {
        match zone_folders("zone/red", vec![checkout(branch), zone()]) {
            Ok(folders) => {
                assert!(!refused, "{case}: {folders:?}");
                let paths = folders.iter().map(|(tree, _)| tree.path.as_path()).collect::<Vec<_>>();
                assert_eq!(paths, [Path::new("/w/zone")], "{case}");
            }
            Err(FolderError::CheckoutFolder { path }) => {
                assert!(refused, "{case}");
                assert_eq!(path, Path::new("/w/checkout"), "{case}");
            }
            Err(error) => panic!("{case}: {error:?}"),
        }
    }
}
