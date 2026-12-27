// codechi:test rit
//! zone_commit_apply_report: a held op log lock is busy naming its holder and that the commit was written but the zone
//! branch did not move; a protected ref is refused naming it; a lock file error is a failure saying the zone branch may
//! or may not have moved; any other op log error is a failure naming the move.

use std::path::PathBuf;

use wuji_types::{GitError, LockError, LockRecord, Oid, OplogError};

use super::zone_commit_apply_report;
use verbs::report::{ExitCode, OutValue, Report};

const TIP: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn an_apply_error_is_busy_refused_or_failed_in_the_clis_words() {
    let rows = [
        (
            "held op log lock",
            OplogError::Lock(LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
                holder: LockRecord {
                    start: None,
                    pid: 4242,
                    host: "build-7".to_string(),
                    key: "join-a1b2".to_string(),
                    since: 1_763_100_000,
                },
                removed_guards: Vec::new(),
            }),
            Report {
                verb: "commit-files".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); the commit 2222222222222222222222222222222222222222 was \
                             written and the folder's index set for the named paths; refs/heads/zone/cli did not move"
                    .to_string()],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: vec![
                    ("holder_pid".to_string(), OutValue::Number(4242)),
                    ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                    ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                    ("since".to_string(), OutValue::Number(1_763_100_000)),
                ],
            },
        ),
        (
            "protected",
            OplogError::Protected {
                refname: "refs/heads/zone/cli".to_string(),
                current: Some(oid(TIP)),
                new: oid(COMMIT),
                by: "publish".to_string(),
            },
            Report {
                verb: "commit-files".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["refs/heads/zone/cli is protected by publish: moving it from \
                             1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not \
                             a fast-forward, so nothing moved"
                    .to_string()],
                owner: Some("whoever publishes this repository".to_string()),
                next: "find what moved refs/heads/zone/cli with ccwuji log --ref refs/heads/zone/cli, then repeat"
                    .to_string(),
                fields: Vec::new(),
            },
        ),
        (
            "another op log error",
            OplogError::Malformed { line: Some(3), reason: "oplog reason text".to_string() },
            Report {
                verb: "commit-files".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["the op log could not move refs/heads/zone/cli to 2222222222222222222222222222222222222222; \
                             the commit was written and the folder's index set for the named paths"
                    .to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
        (
            "an op log lock file error",
            OplogError::Lock(LockError::Io {
                path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
                source: std::io::Error::other("lock io text"),
                removed_guards: Vec::new(),
            }),
            Report {
                verb: "commit-files".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["the op log's lock could not be taken or released, so refs/heads/zone/cli may or may not \
                             have moved; the commit was written and the folder's index set for the named paths"
                    .to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
        (
            "git inside the op log",
            OplogError::Git(GitError {
                args: vec!["update-ref".to_string(), "--stdin".to_string()],
                code: Some(128),
                stderr: "fatal: cannot lock ref 'refs/heads/zone/cli'\nmore\n".to_string(),
            }),
            Report {
                verb: "commit-files".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec![
                    "git failed inside the op log: git update-ref --stdin: exit code 128: fatal: cannot lock \
                     ref 'refs/heads/zone/cli'\nmore"
                        .to_string(),
                    format!("the commit {COMMIT} was written and the folder's index set for the named paths"),
                ],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(
            zone_commit_apply_report("commit-files", "refs/heads/zone/cli", &oid(COMMIT), &error),
            expected,
            "{name}"
        );
    }
}
