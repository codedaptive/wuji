//! sweep_build_failure_report: sweep_refs deleted its refs, then sweep_build failed. Exit 5, naming each deleted ref
//! and why the build dirs were not cleared; it never says nothing half-done is left (the refs are gone), and a repeat
//! sweeps only the build dirs. A held op log lock is still exit 5, worded as a lock not taken.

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
fn a_held_op_log_lock_is_a_lock_not_taken_and_still_a_failure() {
    let oplog = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let shown = oplog.to_string();
    let report = sweep_build_failure_report(&deleted(), &FolderError::Oplog(oplog));
    assert_eq!(report, expected("a lock could not be taken"));
    assert!(!format!("{report:?}").contains(&shown), "{report:?}");
}
