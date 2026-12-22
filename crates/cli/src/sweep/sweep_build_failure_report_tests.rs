// codechi:test rit
//! sweep_build_failure_report: sweep_refs deleted its refs, then sweep_build failed. Exit 5 naming each deleted ref
//! and why the build dirs were not cleared; it never says nothing half-done is left (the refs are gone), and a repeat
//! sweeps only the build dirs. A lock error is the lock report's after the deleted refs: a held lock is busy (exit 4)
//! naming its holder, a lock error it has no words for stays exit 5, and the deleted field follows its fields. A
//! folders refusal carries folder_error_owner's owner.

use std::path::PathBuf;

use folders::FolderError;
use gitio::GitError;
use oplog::{LockError, LockRecord, OplogError};

use super::sweep_build_failure_report;
use crate::report::{ExitCode, OutValue, Report};

const FIRST: &str = "the refs listed were deleted; clearing the idle build dirs failed";

fn deleted() -> Vec<String> {
    vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]
}

fn expected(why: &str) -> Report {
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![
            FIRST.to_string(),
            "deleted refs/wuji/replayed/gone/abc".to_string(),
            "deleted refs/t3/old".to_string(),
            why.to_string(),
        ],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: vec![(
            "deleted".to_string(),
            OutValue::Texts(vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]),
        )],
    }
}

fn git_error() -> GitError {
    GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "fatal: gitio text 5521".to_string() }
}

#[test]
fn an_io_failure_lists_the_deleted_refs_then_folder_error_whys_line() {
    let error = FolderError::Io { path: PathBuf::from("/w/fix-1/target"), source: std::io::Error::other("disk gone") };
    assert_eq!(sweep_build_failure_report(&deleted(), &error), expected("/w/fix-1/target: disk gone"));
}

#[test]
fn a_zone_folder_is_owned_by_the_zones_coordinator() {
    let error = FolderError::ZoneFolder { path: PathBuf::from("/w/core"), zone: "core".to_string() };
    assert_eq!(sweep_build_failure_report(&deleted(), &error).owner.as_deref(), Some("the zone's coordinator"));
}

#[test]
fn a_git_failure_is_in_the_clis_words_without_gitios_text() {
    let report = sweep_build_failure_report(&deleted(), &FolderError::Git(git_error()));
    assert_eq!(report, expected("a git run failed"));
    assert!(!format!("{report:?}").contains("5521"), "{report:?}");
}

#[test]
fn an_oplog_failure_is_in_the_clis_words() {
    let error = FolderError::Oplog(OplogError::Malformed { line: None, reason: "no op_id".to_string() });
    assert_eq!(sweep_build_failure_report(&deleted(), &error), expected("the op log could not be read or written"));
}

#[test]
fn a_disk_probe_failure_names_the_path_and_reason() {
    let error = FolderError::DiskProbe { path: PathBuf::from("/w"), reason: "df failed".to_string() };
    assert_eq!(
        sweep_build_failure_report(&deleted(), &error),
        expected("the free disk at /w could not be read: df failed")
    );
}

#[test]
fn it_never_says_nothing_half_done_is_left() {
    let errors = [
        FolderError::Git(git_error()),
        FolderError::Io { path: PathBuf::from("/w/a"), source: std::io::Error::other("disk gone") },
    ];
    for error in errors {
        let report = sweep_build_failure_report(&deleted(), &error);
        assert!(!report.lines.iter().any(|line| line.contains("nothing half-done")), "{report:?}");
        assert_eq!(report.exit as i32, 5);
    }
}

#[test]
fn a_step_refused_lists_the_deleted_refs_then_folder_error_whys_line() {
    let error = FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() };
    assert_eq!(
        sweep_build_failure_report(&deleted(), &error),
        expected("refused by its step: git worktree remove: contains untracked files")
    );
}

#[test]
fn a_lock_error_is_the_lock_reports_after_the_deleted_refs() {
    let held = || LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    };
    let lines = |last: &str| {
        vec![
            FIRST.to_string(),
            "deleted refs/wuji/replayed/gone/abc".to_string(),
            "deleted refs/t3/old".to_string(),
            last.to_string(),
        ]
    };
    let deleted_field = || {
        (
            "deleted".to_string(),
            OutValue::Texts(vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]),
        )
    };
    let busy = Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: lines(
            "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 \
             (unix seconds); the build dirs were not cleared",
        ),
        owner: Some("pid 4242 on build-7".to_string()),
        next: "repeat the same command later".to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
            deleted_field(),
        ],
    };
    let host_unknown = LockError::HostUnknown("no hostname".to_string());
    let host_unknown_line = host_unknown.to_string();
    let failed = Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines(&host_unknown_line),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: vec![deleted_field()],
    };
    let rows = [
        ("folder lock held", FolderError::Lock(held()), busy.clone()),
        ("op log lock held", FolderError::Oplog(OplogError::Lock(held())), busy),
        ("host unknown", FolderError::Lock(host_unknown), failed),
    ];
    for (name, error, expected) in rows {
        assert_eq!(sweep_build_failure_report(&deleted(), &error), expected, "{name}");
    }
}
