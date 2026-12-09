//! oplog_failure_report: a git failure in the op log names git's args, exit code and first stderr line; a held op
//! log lock is busy naming its holder; a protected ref is refused naming the ref, its protector and the move; any
//! other op log error is one line.

use std::path::PathBuf;

use gitio::{GitError, Oid};
use oplog::{LockError, LockRecord, OplogError};

use super::oplog_failure_report;
use crate::report::{ExitCode, OutValue, Report};

fn git(code: Option<i32>, stderr: &str) -> OplogError {
    OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code,
        stderr: stderr.to_string(),
    })
}

fn failed(lines: &[&str]) -> Report {
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn oplog_failure_report_names_a_git_failure_and_nothing_else() {
    let rows = [
        (
            "git with an exit code",
            git(Some(128), "fatal: cannot lock ref 'refs/heads/x'\nmore\n"),
            failed(&[
                "git failed inside the op log",
                "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/x'",
            ]),
        ),
        (
            "git with no exit code",
            git(None, "  killed  \n"),
            failed(&[
                "git failed inside the op log",
                "git update-ref --stdin exited with no exit code: killed",
            ]),
        ),
        (
            "not a git failure",
            OplogError::Malformed { line: None, reason: "oplog text".to_string() },
            failed(&["the op log could not be read or written"]),
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(oplog_failure_report("land", &error), expected, "{name}");
    }
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let error = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let report = oplog_failure_report("land", &error);
    assert_eq!(
        report,
        Report {
            verb: "land".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                         since 1763100000 (unix seconds); nothing ran"
                .to_string()],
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
    assert!(!format!("{report:?}").contains(&error.to_string()));
}

#[test]
fn a_protected_ref_is_refused_naming_the_ref_its_protector_and_the_move() {
    let oid = |hex: &str| Oid::parse(hex).unwrap();
    let protected = |current: Option<Oid>, new: Oid| OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current,
        new,
        by: "the publish guard".to_string(),
    };
    let a = "1111111111111111111111111111111111111111";
    let b = "2222222222222222222222222222222222222222";
    let rows = [
        (
            "a move",
            protected(Some(oid(a)), oid(b)),
            "refs/heads/main is protected by the publish guard: moving it from 1111111111111111111111111111111111111111 \
             to 2222222222222222222222222222222222222222 is not a fast-forward, so nothing moved",
        ),
        (
            "a move from nothing",
            protected(None, oid(b)),
            "refs/heads/main is protected by the publish guard: moving it from nothing to \
             2222222222222222222222222222222222222222 is not a fast-forward, so nothing moved",
        ),
        (
            "a delete",
            protected(Some(oid(a)), oid(&"0".repeat(40))),
            "refs/heads/main is protected by the publish guard: deleting it is refused",
        ),
    ];
    for (name, error, line) in rows {
        let expected = Report {
            verb: "land".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![line.to_string()],
            owner: Some("whoever publishes this repository".to_string()),
            next: "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat".to_string(),
            fields: Vec::new(),
        };
        assert_eq!(oplog_failure_report("land", &error), expected, "{name}");
    }
}
