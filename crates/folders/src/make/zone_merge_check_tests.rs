// codechi:test rit
//! zone_merge_check: a zone record takes a merge of zones or none; request and attempt records, an empty merge, a
//! request partner and a bad zone name are refused.

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::zone_merge_check::zone_merge_check;
use super::FolderError;
use crate::record::{FolderKind, FolderRecord, RecordedBase, RequestPartner};

fn tip() -> Oid {
    Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap()
}

fn record(kind: FolderKind) -> FolderRecord {
    let request = (kind != FolderKind::Zone).then(|| "one".to_string());
    FolderRecord {
        kind,
        zone: "red".to_string(),
        request,
        base: tip(),
        work_order_paths: vec!["kit/zone".to_string()],
        needed_paths: Vec::new(),
        parent: None,
    }
}

fn merge(partners: &[(&str, Option<&str>)]) -> RecordedBase {
    RecordedBase {
        base: tip(),
        partners: partners
            .iter()
            .map(|(zone, request)| RequestPartner {
                zone: zone.to_string(),
                request: request.map(str::to_string),
                tip: tip(),
            })
            .collect(),
    }
}

/// What zone_merge_check answers: Ok, DifferentFolder carrying the path and record, or Plan whose reason holds
/// the text given.
enum Expected {
    Ok,
    Different(PathBuf, FolderRecord),
    Plan(&'static str),
}

#[test]
fn a_zone_record_takes_a_merge_of_zones_and_every_other_case_is_refused() {
    let folder = Path::new("/work/folder");
    let rows: [(&str, FolderRecord, Option<RecordedBase>, Expected); 9] = [
        ("zone, no merge", record(FolderKind::Zone), None, Expected::Ok),
        ("zone, one zone partner", record(FolderKind::Zone), Some(merge(&[("blue", None)])), Expected::Ok),
        ("zone, two zone partners", record(FolderKind::Zone), Some(merge(&[("blue", None), ("green", None)])), Expected::Ok),
        (
            "request, no merge",
            record(FolderKind::Request),
            None,
            Expected::Different(PathBuf::from("/work/folder"), record(FolderKind::Request)),
        ),
        (
            "request, a merge",
            record(FolderKind::Request),
            Some(merge(&[("blue", None)])),
            Expected::Different(PathBuf::from("/work/folder"), record(FolderKind::Request)),
        ),
        (
            "attempt, a merge",
            record(FolderKind::Attempt(2)),
            Some(merge(&[("blue", None)])),
            Expected::Different(PathBuf::from("/work/folder"), record(FolderKind::Attempt(2))),
        ),
        ("zone, empty merge", record(FolderKind::Zone), Some(merge(&[])), Expected::Plan("no partner")),
        (
            "zone, a request partner",
            record(FolderKind::Zone),
            Some(merge(&[("blue", None), ("green", Some("two"))])),
            Expected::Plan("green/two"),
        ),
        ("zone, a bad zone name", record(FolderKind::Zone), Some(merge(&[("bad zone", None)])), Expected::Plan("\"bad zone\"")),
    ];
    for (case, existing, given, expected) in rows {
        match (zone_merge_check(folder, &existing, given.as_ref()), expected) {
            (Ok(()), Expected::Ok) => {}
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
