// codechi:test rit
//! snapshot_failure: an unborn or detached HEAD is a refusal owned by the folder's HEAD, a held op log lock is busy
//! naming the holder with "the snapshot did not run", and every other snapshot error is a failure, for the verb
//! passed, naming the error in its Display form.
//! Unit tests: the error is built as data; its line comes from snapshot's exported, pure Display, and
//! report::failure_report is used directly.

use std::path::PathBuf;

use snapshot::SnapshotError;
use wuji_types::{LockError, LockRecord, OplogError};

use super::snapshot_failure;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn a_bad_target_is_a_failure_naming_it() {
    let error = SnapshotError::BadTarget { reason: "attempt 0".to_string() };
    assert_eq!(
        snapshot_failure("resolve", error),
        Report {
            verb: "resolve".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "the snapshot ref cannot be named: attempt 0".to_string(),
            ],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn an_unborn_head_for_undo_is_refused_naming_the_head() {
    let error = SnapshotError::UnbornHead { folder: PathBuf::from("/w/a") };
    assert_eq!(
        snapshot_failure("undo", error),
        Report {
            verb: "undo".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["HEAD of the folder /w/a has no commit".to_string()],
            owner: Some("the folder's HEAD".to_string()),
            next: "check out the request's branch in the folder, then repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_detached_head_for_folder_keep_is_refused_naming_the_head() {
    let error = SnapshotError::DetachedHead { folder: PathBuf::from("/w/a") };
    assert_eq!(
        snapshot_failure("folder keep", error),
        Report {
            verb: "folder keep".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["HEAD of the folder /w/a names no branch".to_string()],
            owner: Some("the folder's HEAD".to_string()),
            next: "check out the request's branch in the folder, then repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_held_op_log_lock_for_undo_is_busy_and_the_snapshot_did_not_run() {
    let error = SnapshotError::Oplog(OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    }));
    assert_eq!(
        snapshot_failure("undo", error),
        Report {
            verb: "undo".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                 since 1763100000 (unix seconds); the snapshot did not run"
                    .to_string()
            ],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        }
    );
}

#[test]
fn a_commit_that_could_not_be_signed_for_folder_keep_is_signing_failed() {
    let signing = wuji_types::GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let report = snapshot_failure("folder", SnapshotError::Git(signing));
    assert_eq!(report.verb, "folder");
    assert_eq!(report.outcome, "signing-failed");
    assert_eq!(
        report.lines,
        vec![
            "the commit could not be signed: commit.gpgSign is on in this repository's git config",
            "output: fake signer: no key",
        ]
    );
}
