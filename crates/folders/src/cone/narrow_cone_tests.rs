// codechi:test rit
//! narrow_cone: a request narrows to its record's paths, a zone to the caller's (an empty list or "." included), and
//! an attempt is refused.

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::narrow_cone;
use crate::make::FolderError;
use crate::record::{FolderKind, FolderRecord};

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

/// What narrow_cone answers: the paths, DifferentFolder carrying the path and record, or Plan whose reason holds
/// the text given.
enum Expected {
    Paths(&'static [&'static str]),
    Different(PathBuf, FolderRecord),
    Plan(&'static str),
}

#[test]
fn each_kind_of_folder_narrows_to_its_own_cone_or_is_refused() {
    let folder = Path::new("/work/folder");
    let whole_request = FolderRecord {
        work_order_paths: strings(&["."]),
        needed_paths: Vec::new(),
        ..record(FolderKind::Request)
    };
    let rows: [(&str, FolderRecord, &[&str], Expected); 8] = [
        (
            "request: its record's paths, the caller's ignored",
            record(FolderKind::Request),
            &["other"],
            Expected::Paths(&["Cargo.toml", "kit/zone/file", "needed/file"]),
        ),
        (
            "request with no paths given",
            record(FolderKind::Request),
            &[],
            Expected::Paths(&["Cargo.toml", "kit/zone/file", "needed/file"]),
        ),
        (
            "zone: the caller's paths, cleaned",
            record(FolderKind::Zone),
            &["needed/file", "Cargo.toml", "needed/file/"],
            Expected::Paths(&["Cargo.toml", "needed/file"]),
        ),
        ("zone with no paths: git's empty cone", record(FolderKind::Zone), &[], Expected::Paths(&[])),
        ("zone with the whole tree", record(FolderKind::Zone), &["."], Expected::Paths(&["."])),
        ("request whose record holds the whole tree", whole_request, &["other"], Expected::Paths(&["."])),
        ("zone with a bad path", record(FolderKind::Zone), &["../out"], Expected::Plan("\"../out\"")),
        (
            "attempt",
            record(FolderKind::Attempt(1)),
            &["other"],
            Expected::Different(PathBuf::from("/work/folder"), record(FolderKind::Attempt(1))),
        ),
    ];
    for (case, existing, paths, expected) in rows {
        match (narrow_cone(folder, &existing, &strings(paths)), expected) {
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
