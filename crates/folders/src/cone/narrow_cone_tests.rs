// codechi:test rit

use std::path::{Path, PathBuf};

use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, ListedRecord, Oid};

use super::narrow_cone;

fn strings(given: &[&str]) -> Vec<String> {
    given.iter().map(|s| s.to_string()).collect()
}

fn record(kind: FolderKind) -> FolderRecord {
    FolderRecord {
        kind,
        zone: "red".to_string(),
        request: (kind != FolderKind::Zone).then(|| "one".to_string()),
        base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
        work_order_paths: strings(&["kit/zone/file", "Cargo.toml"]),
        needed_paths: strings(&["needed/file"]),
        parent: None,
    }
}

fn folder(kind: FolderKind) -> ListedRecord {
    ListedRecord::Folder(record(kind))
}

fn checkout(paths: &[&str]) -> ListedRecord {
    ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
        paths: strings(paths),
        actor: "agent-a".to_string(),
    })
}

enum Expected {
    Paths(&'static [&'static str]),
    Different(PathBuf, FolderRecord),
    Plan(&'static str),
}

#[test]
fn each_kind_of_folder_narrows_to_its_own_cone_or_is_refused() {
    let path = Path::new("/work/folder");
    let whole_request = ListedRecord::Folder(FolderRecord {
        work_order_paths: strings(&["."]),
        needed_paths: Vec::new(),
        ..record(FolderKind::Request)
    });
    let rows: [(&str, ListedRecord, &[&str], Expected); 11] = [
        (
            "request: its record's paths, the caller's ignored",
            folder(FolderKind::Request),
            &["other"],
            Expected::Paths(&["Cargo.toml", "kit/zone/file", "needed/file"]),
        ),
        (
            "request with no paths given",
            folder(FolderKind::Request),
            &[],
            Expected::Paths(&["Cargo.toml", "kit/zone/file", "needed/file"]),
        ),
        (
            "zone: the caller's paths, cleaned",
            folder(FolderKind::Zone),
            &["needed/file", "Cargo.toml", "needed/file/"],
            Expected::Paths(&["Cargo.toml", "needed/file"]),
        ),
        ("zone with no paths: git's empty cone", folder(FolderKind::Zone), &[], Expected::Paths(&[])),
        ("zone with the whole tree", folder(FolderKind::Zone), &["."], Expected::Paths(&["."])),
        ("request whose record holds the whole tree", whole_request, &["other"], Expected::Paths(&["."])),
        ("zone with a bad path", folder(FolderKind::Zone), &["../out"], Expected::Plan("\"../out\"")),
        (
            "attempt",
            folder(FolderKind::Attempt(1)),
            &["other"],
            Expected::Different(PathBuf::from("/work/folder"), record(FolderKind::Attempt(1))),
        ),
        (
            "checkout: its record's paths, the caller's ignored",
            checkout(&["needed/file", "kit/zone"]),
            &["other"],
            Expected::Paths(&["kit/zone", "needed/file"]),
        ),
        ("checkout whose record holds the whole tree", checkout(&["."]), &[], Expected::Paths(&["."])),
        ("checkout whose record names no path", checkout(&[]), &["other"], Expected::Plan("no sparse paths given")),
    ];
    for (case, existing, paths, expected) in rows {
        match (narrow_cone(path, &existing, &strings(paths)), expected) {
            (Ok(cone), Expected::Paths(want)) => assert_eq!(cone, strings(want), "{case}"),
            (Err(FolderError::DifferentFolder { path, existing }), Expected::Different(want_path, want_existing)) => {
                assert_eq!(path, want_path, "{case}");
                assert_eq!(existing, want_existing, "{case}");
            }
            (Err(FolderError::Plan(error)), Expected::Plan(text)) => {
                assert!(error.reason.contains(text), "{case}: {}", error.reason)
            }
            (other, _) => panic!("{case}: unexpected {other:?}"),
        }
    }
}
