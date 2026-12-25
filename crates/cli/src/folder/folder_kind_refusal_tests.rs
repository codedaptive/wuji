// codechi:test rit
//! folder_kind_refusal: release takes only a request folder, widen and narrow a request or zone folder; every other
//! kind is refused naming what it is, with a next for the harness.

use std::path::Path;

use folders::{FolderKind, FolderRecord};
use wuji_types::Oid;

use super::folder_kind_refusal;
use crate::report::{ExitCode, Report};

fn record(kind: FolderKind, request: Option<&str>) -> FolderRecord {
    FolderRecord {
        kind,
        zone: "core".to_string(),
        request: request.map(str::to_string),
        base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    }
}

fn refused(first: &str, next: &str) -> Option<Report> {
    Some(Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![first.to_string(), "nothing changed".to_string()],
        owner: Some("the harness that makes Wuji folders".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    })
}

#[test]
fn folder_kind_refusal_cases() {
    let keep_then = |sub: &str| {
        format!(
            "ccwuji folder keep <k> --actor <name> or ccwuji folder drop --actor <name> in the request's folder, then \
             ccwuji folder {sub} <request folder path> --actor <name>"
        )
    };
    let rows: Vec<(&str, FolderRecord, Option<Report>)> = vec![
        ("release", record(FolderKind::Request, Some("fix")), None),
        ("widen", record(FolderKind::Request, Some("fix")), None),
        ("narrow", record(FolderKind::Zone, None), None),
        ("widen", record(FolderKind::Zone, None), None),
        (
            "release",
            record(FolderKind::Zone, None),
            refused(
                "/w/f is the zone folder of zone core: ccwuji folder release takes a request folder",
                "ccwuji folder release <request folder path> --actor <name>",
            ),
        ),
        (
            "release",
            record(FolderKind::Attempt(2), Some("fix")),
            refused(
                "/w/f is attempt folder 2 of request fix in zone core: ccwuji folder release takes a request folder",
                &keep_then("release"),
            ),
        ),
        (
            "narrow",
            record(FolderKind::Attempt(1), Some("fix")),
            refused(
                "/w/f is attempt folder 1 of request fix in zone core: ccwuji folder narrow takes a request or zone \
                 folder",
                &keep_then("narrow"),
            ),
        ),
    ];
    for (sub, record, expected) in rows {
        assert_eq!(folder_kind_refusal(sub, Path::new("/w/f"), &record), expected, "{sub} {:?}", record.kind);
    }
}
