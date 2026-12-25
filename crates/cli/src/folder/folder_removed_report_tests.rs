// codechi:test zut

use std::path::{Path, PathBuf};

use folders::{ContentOn, FolderKind, FolderRecord, GoneEvidence, Kept, Removed};
use wuji_types::Oid;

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
    let gone = || GoneEvidence { record_volume: 7, ancestor: PathBuf::from("/w"), ancestor_volume: 7 };
    let kept = |on| Some(Kept { ref_name: "refs/wuji/dropped/core/fix-1/op-1/branch".to_string(), on });
    let rows = [
        (
            "present",
            Removed::Present { kept: None },
            "removed the request folder of request fix-1 in zone core at /w/fix, with its branch and its snapshot ref",
            "present",
            None,
        ),
        (
            "gone",
            Removed::Gone { evidence: gone(), kept: None },
            "removed /w/fix: its folder was already gone; its worktree entry, branch and snapshot ref are removed",
            "gone",
            None,
        ),
        (
            "present kept zone",
            Removed::Present { kept: kept(ContentOn::Zone) },
            "removed /w/fix: its changes are on zone; its branch tip is kept at refs/wuji/dropped/core/fix-1/op-1/branch",
            "present",
            Some("zone"),
        ),
        (
            "present kept origin",
            Removed::Present { kept: kept(ContentOn::Origin) },
            "removed /w/fix: its changes are on origin; its branch tip is kept at refs/wuji/dropped/core/fix-1/op-1/branch",
            "present",
            Some("origin"),
        ),
        (
            "gone kept zone",
            Removed::Gone { evidence: gone(), kept: kept(ContentOn::Zone) },
            "removed /w/fix: its folder was already gone; its changes are on zone; its branch tip is kept at refs/wuji/dropped/core/fix-1/op-1/branch",
            "gone",
            Some("zone"),
        ),
    ];
    for (case, removed, line, presence, on) in rows {
        let (next, kept_field) = match on {
            Some(on) => (
                "nothing more for this request; its kept refs go only by ccwuji sweep --ref <full ref name>",
                OutValue::Object(vec![
                    ("ref".to_string(), OutValue::Text("refs/wuji/dropped/core/fix-1/op-1/branch".to_string())),
                    ("on".to_string(), OutValue::Text(on.to_string())),
                ]),
            ),
            None => ("nothing more for this request", OutValue::Null),
        };
        assert_eq!(
            folder_removed_report(Path::new("/w/fix"), &record, &removed),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Done,
                outcome: "removed".to_string(),
                lines: vec![line.to_string()],
                owner: None,
                next: next.to_string(),
                fields: vec![
                    ("path".to_string(), OutValue::Text("/w/fix".to_string())),
                    ("zone".to_string(), OutValue::Text("core".to_string())),
                    ("request".to_string(), OutValue::Text("fix-1".to_string())),
                    ("presence".to_string(), OutValue::Text(presence.to_string())),
                    ("kept".to_string(), kept_field),
                ],
            },
            "{case}"
        );
    }
}
