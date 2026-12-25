// codechi:test rit
//! refresh_folder_refusal: a zone folder is not refused; a request or attempt folder is, naming what it is; a request
//! folder's next is cd to it, then ccwuji join, an attempt folder's is to settle the attempts first (SPEC-cli 05).

use std::path::Path;

use wuji_types::{FolderKind, FolderRecord, Oid};

use super::refresh_folder_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, Report};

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

const ATTEMPT_NEXT: &str = "keep or drop the attempts, then ccwuji join in the request's folder";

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
fn only_a_zone_folder_is_not_refused() {
    let rows: Vec<(&str, FolderRecord, Option<Report>)> = vec![
        ("zone", record(FolderKind::Zone, None), None),
        (
            "request",
            record(FolderKind::Request, Some("fix-1")),
            refused(
                "/w/f is the request folder of request fix-1 in zone core: ccwuji folder refresh runs on a zone folder",
                "cd /w/f, then ccwuji join",
            ),
        ),
        (
            "attempt",
            record(FolderKind::Attempt(2), Some("fix-1")),
            refused(
                "/w/f is attempt folder 2 of request fix-1 in zone core: ccwuji folder refresh runs on a zone folder",
                ATTEMPT_NEXT,
            ),
        ),
        (
            "attempt naming no request",
            record(FolderKind::Attempt(1), None),
            refused(
                "/w/f is attempt folder 1 of request (none) in zone core: ccwuji folder refresh runs on a zone folder",
                ATTEMPT_NEXT,
            ),
        ),
    ];
    for (name, record, expected) in rows {
        assert_eq!(refresh_folder_refusal(Path::new("/w/f"), &record), expected, "row {name}");
    }
}

#[test]
fn a_request_folder_path_is_printed_quoted_in_its_next_when_a_shell_needs_it() {
    let rows = [("/w/f 1", "cd '/w/f 1', then ccwuji join")];
    for (path, expected) in rows {
        let report = refresh_folder_refusal(Path::new(path), &record(FolderKind::Request, Some("fix-1")))
            .expect("a request folder is refused");
        assert_eq!(fill_next_words(&report.next, |w| shell_word_for(w, false)), expected, "path {path}");
    }
}
