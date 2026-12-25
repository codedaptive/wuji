// codechi:test zut
use std::path::PathBuf;

use wuji_types::{CheckoutRecord, DiskReport, FolderDisk, FolderKind, FolderRecord, GoneEvidence, ListedRecord, Oid, SkipKind, SkippedFolder, SweepEstimate, UnsavedCounts};

use super::{disk_report, FolderHolds, JoinedAnswer};
use verbs::report::{ExitCode, OutValue, Report};

const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const REASON: &str = "folders reason text 8812";

fn folder(path: &str, kind: FolderKind, request: Option<&str>, files_bytes: u64, build_bytes: u64) -> FolderDisk {
    FolderDisk {
        path: PathBuf::from(path),
        record: ListedRecord::Folder(FolderRecord {
            kind,
            zone: "core".to_string(),
            request: request.map(str::to_string),
            base: Oid::parse(BASE).expect("a valid oid"),
            work_order_paths: Vec::new(),
            needed_paths: Vec::new(),
            parent: None,
        }),
        volume: None,
        files_bytes,
        build_bytes,
        newest: Some(1_763_100_000),
    }
}

pub(super) fn disk(request_build_bytes: u64) -> DiskReport {
    DiskReport {
        folders: vec![
            folder("/w/core", FolderKind::Zone, None, 1000, 0),
            folder("/w/fix-1", FolderKind::Request, Some("fix-1"), 300, request_build_bytes),
        ],
        skipped: vec![],
        store_bytes: 50_000,
        refs: vec![("refs/heads".to_string(), 12), ("refs/wuji".to_string(), 7)],
        sweep: SweepEstimate { bytes: 4096, reason: Some(REASON.to_string()) },
    }
}

pub(super) fn gone() -> SkippedFolder {
    SkippedFolder {
        path: "/w/gone".into(),
        record: folder("/w/gone", FolderKind::Request, Some("gone"), 0, 0).record,
        kind: SkipKind::Gone {
            evidence: GoneEvidence { record_volume: 1, ancestor: "/w".into(), ancestor_volume: 1 },
        },
    }
}

#[test]
fn skipped_folders_precede_the_store_in_listing_order() {
    for (bytes, next) in [
        (2000, "the step on each skipped folder's line, then ccwuji sweep --idle-days <n> --actor <name>"),
        (0, "the step on each skipped folder's line"),
    ] {
        let mut report = disk(bytes);
        report.skipped = vec![gone(), SkippedFolder {
            path: "/w/locked".into(),
            record: folder("/w/locked", FolderKind::Request, Some("locked"), 0, 0).record,
            kind: SkipKind::Unreadable { why: "/w/locked: Permission denied (os error 13)".into() },
        }];
        let result = disk_report(&report, &HOLDS);
        assert_eq!(result.exit, ExitCode::Done);
        assert_eq!(result.outcome, "measured");
        assert_eq!(result.next, next);
        assert_eq!(result.lines[4..7], [
            "/w/gone was not measured: its folder is gone; next: ccwuji folder remove /w/gone --actor <name>",
            "/w/locked was not measured: it cannot be read: /w/locked: Permission denied (os error 13); next: make /w/locked readable by this user, then repeat ccwuji disk --actor <name>",
            "object store: 50000 bytes, counted once",
        ]);
        assert_eq!(result.fields[4], ("skipped".into(), OutValue::Raw(vec![
            r#"{"path":"/w/gone","presence":"gone","why":null,"next":"ccwuji folder remove /w/gone --actor <name>"}"#.into(),
            r#"{"path":"/w/locked","presence":"unreadable","why":"/w/locked: Permission denied (os error 13)","next":"make /w/locked readable by this user, then repeat ccwuji disk --actor <name>"}"#.into(),
        ])));
    }
}

const HOLDS: [FolderHolds; 2] = [
    FolderHolds { unsaved: UnsavedCounts { tracked: 3, untracked: 4 }, joined: JoinedAnswer::ZoneFolder },
    FolderHolds { unsaved: UnsavedCounts { tracked: 0, untracked: 0 }, joined: JoinedAnswer::Joined },
];

#[test]
fn a_zone_and_a_request_folder_are_measured_with_the_store_counted_once() {
    assert_eq!(
        disk_report(&disk(2000), &HOLDS),
        Report {
            verb: "disk".to_string(),
            exit: ExitCode::Done,
            outcome: "measured".to_string(),
            lines: vec![
                "/w/core: the zone folder of zone core; files 1000 bytes, build 0 bytes".to_string(),
                "/w/core: unsaved 3 tracked, 4 untracked; a zone folder has no joined answer".to_string(),
                "/w/fix-1: the request folder of request fix-1 in zone core; files 300 bytes, build 2000 bytes"
                    .to_string(),
                "/w/fix-1: unsaved 0 tracked, 0 untracked; joined to zone core".to_string(),
                "object store: 50000 bytes, counted once".to_string(),
                "refs by namespace: refs/heads 12, refs/wuji 7".to_string(),
                "a ccwuji sweep with no --idle-days frees up to 4096 bytes".to_string(),
            ],
            owner: None,
            next: "ccwuji sweep --idle-days <n> --actor <name>".to_string(),
            fields: vec![
                ("folders".to_string(), OutValue::Texts(vec!["/w/core".to_string(), "/w/fix-1".to_string()])),
                ("store_bytes".to_string(), OutValue::Number(50_000)),
                ("refs".to_string(), OutValue::Texts(vec!["refs/heads 12".to_string(), "refs/wuji 7".to_string()])),
                ("sweep_bytes".to_string(), OutValue::Number(4096)),
                ("skipped".to_string(), OutValue::Raw(vec![])),
                (
                    "holds".to_string(),
                    OutValue::Raw(vec![
                        r#"{"path":"/w/core","tracked":3,"untracked":4,"joined":null,"no_joined_answer":"a zone folder"}"#.to_string(),
                        r#"{"path":"/w/fix-1","tracked":0,"untracked":0,"joined":true,"no_joined_answer":null}"#.to_string(),
                    ]),
                ),
            ],
        }
    );
}

#[test]
fn an_attempt_folder_is_named_with_its_number() {
    let mut report = disk(0);
    report.folders = vec![folder("/w/tries/try-2", FolderKind::Attempt(2), Some("fix-1"), 10, 20)];
    assert_eq!(
        disk_report(&report, &HOLDS[1..]).lines[0],
        "/w/tries/try-2: attempt folder 2 of request fix-1 in zone core; files 10 bytes, build 20 bytes"
    );
}

#[test]
fn a_checkout_is_listed_with_its_parent_and_branch() {
    let mut report = disk(0);
    report.folders = vec![FolderDisk {
        record: ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/work-a".to_string(),
            parent: "refs/heads/main".to_string(),
            base: Oid::parse(BASE).expect("a valid oid"),
            paths: vec!["src".to_string()],
            actor: "work-a".to_string(),
        }),
        ..folder("/w/a", FolderKind::Request, None, 10, 20)
    }];
    let held = [FolderHolds {
        unsaved: UnsavedCounts { tracked: 1, untracked: 2 },
        joined: JoinedAnswer::Unknown("a checkout".to_string()),
    }];
    assert_eq!(
        disk_report(&report, &held).lines[..2],
        [
            "/w/a is a checkout of main on work-a",
            "/w/a: files 10 bytes, build 20 bytes; unsaved 1 tracked, 2 untracked",
        ]
    );
}

#[test]
fn no_build_bytes_anywhere_leaves_nothing_to_do() {
    assert_eq!(disk_report(&disk(0), &HOLDS).next, "nothing to do");
}

#[test]
fn any_build_bytes_point_at_a_sweep_of_idle_build_dirs() {
    assert_eq!(disk_report(&disk(1), &HOLDS).next, "ccwuji sweep --idle-days <n> --actor <name>");
}

#[test]
fn folders_reason_text_is_never_printed() {
    let printed = format!("{:?}", disk_report(&disk(2000), &HOLDS));
    assert!(!printed.contains(REASON), "{printed}");
}

#[test]
fn the_store_line_appears_once_whatever_the_number_of_folders() {
    let lines = disk_report(&disk(2000), &HOLDS).lines;
    assert_eq!(lines.iter().filter(|line| line.starts_with("object store: ")).count(), 1);
}

#[test]
fn an_unjoined_request_says_not_joined_under_its_bytes_line() {
    let held = [
        HOLDS[0].clone(),
        FolderHolds { unsaved: UnsavedCounts { tracked: 1, untracked: 2 }, joined: JoinedAnswer::NotJoined },
    ];
    let report = disk_report(&disk(0), &held);
    assert_eq!(report.lines[3], "/w/fix-1: unsaved 1 tracked, 2 untracked; not joined to zone core");
    assert_eq!(
        report.fields.last(),
        Some(&(
            "holds".to_string(),
            OutValue::Raw(vec![
                r#"{"path":"/w/core","tracked":3,"untracked":4,"joined":null,"no_joined_answer":"a zone folder"}"#.to_string(),
                r#"{"path":"/w/fix-1","tracked":1,"untracked":2,"joined":false,"no_joined_answer":null}"#.to_string(),
            ])
        ))
    );
}

#[test]
fn no_line_says_safe() {
    for joined in [JoinedAnswer::Joined, JoinedAnswer::NotJoined, JoinedAnswer::Unknown("x".to_string())] {
        let held = [HOLDS[0].clone(), FolderHolds { unsaved: UnsavedCounts::default(), joined }];
        let report = disk_report(&disk(2000), &held);
        assert!(report.lines.iter().all(|line| !line.to_lowercase().contains("safe")), "{:?}", report.lines);
    }
}

#[test]
fn an_unknown_joined_answer_is_reported_among_the_answered_folders() {
    let mut report = disk(0);
    report.folders.push(folder("/w/fix-2", FolderKind::Request, Some("fix-2"), 40, 0));
    let held = [
        HOLDS[0].clone(),
        HOLDS[1].clone(),
        FolderHolds {
            unsaved: UnsavedCounts { tracked: 3, untracked: 0 },
            joined: JoinedAnswer::Unknown("the branch refs/heads/req/core/fix-2 does not exist".to_string()),
        },
    ];
    let disk = disk_report(&report, &held);
    assert_eq!(disk.exit, ExitCode::Done);
    assert_eq!(disk.outcome, "measured");
    assert_eq!(
        disk.lines[..6],
        [
            "/w/core: the zone folder of zone core; files 1000 bytes, build 0 bytes",
            "/w/core: unsaved 3 tracked, 4 untracked; a zone folder has no joined answer",
            "/w/fix-1: the request folder of request fix-1 in zone core; files 300 bytes, build 0 bytes",
            "/w/fix-1: unsaved 0 tracked, 0 untracked; joined to zone core",
            "/w/fix-2: the request folder of request fix-2 in zone core; files 40 bytes, build 0 bytes",
            "/w/fix-2: unsaved 3 tracked, 0 untracked; joined unknown: the branch refs/heads/req/core/fix-2 does not exist",
        ]
    );
    assert_eq!(
        disk.fields.last(),
        Some(&(
            "holds".to_string(),
            OutValue::Raw(vec![
                r#"{"path":"/w/core","tracked":3,"untracked":4,"joined":null,"no_joined_answer":"a zone folder"}"#
                    .to_string(),
                r#"{"path":"/w/fix-1","tracked":0,"untracked":0,"joined":true,"no_joined_answer":null}"#.to_string(),
                r#"{"path":"/w/fix-2","tracked":3,"untracked":0,"joined":null,"no_joined_answer":"the branch refs/heads/req/core/fix-2 does not exist"}"#
                    .to_string(),
            ])
        ))
    );
}
