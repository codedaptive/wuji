// codechi:test rit
//! folder_removed_report: a request folder removed, present or gone, its request and zone named, its presence in the
//! JSON, and nothing more to do.

use std::path::{Path, PathBuf};

use folders::{FolderKind, FolderRecord, GoneEvidence, Removed};
use gitio::Oid;

use super::folder_removed_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn a_request_folder_removed_present_or_gone() {
    let record = FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("fix-1".to_string()),
        base: Oid::parse(&"e".repeat(40)).expect("a valid oid"),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: Some("zone/core".to_string()),
    };
    let gone = Removed::Gone {
        evidence: GoneEvidence { record_volume: 7, ancestor: PathBuf::from("/w"), ancestor_volume: 7 },
    };
    let rows: [(&str, Removed, &str, &str); 2] = [
        (
            "present",
            Removed::Present,
            "removed the request folder of request fix-1 in zone core at /w/fix, with its branch and its snapshot ref",
            "present",
        ),
        (
            "gone",
            gone,
            "removed /w/fix: its folder was already gone; its worktree entry, branch and snapshot ref are removed",
            "gone",
        ),
    ];
    for (case, removed, line, presence) in rows {
        assert_eq!(
            folder_removed_report(Path::new("/w/fix"), &record, &removed),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Done,
                outcome: "removed".to_string(),
                lines: vec![line.to_string()],
                owner: None,
                next: "nothing more for this request".to_string(),
                fields: vec![
                    ("path".to_string(), OutValue::Text("/w/fix".to_string())),
                    ("zone".to_string(), OutValue::Text("core".to_string())),
                    ("request".to_string(), OutValue::Text("fix-1".to_string())),
                    ("presence".to_string(), OutValue::Text(presence.to_string())),
                ],
            },
            "{case}"
        );
    }
}
