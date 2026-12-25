// codechi:test rit
use std::path::PathBuf;

use wuji_types::{
    ChangeId, GitError, LandingStateError, Oid, OpPhase, OpRecord, OpResult, OplogError, SquashError, WithdrawError,
};

use super::withdraw_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, Report};

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-withdraw:refs/wuji/squash/core:op-7".to_string(),
        kind: "land-withdraw".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn protected(new: &str) -> WithdrawError {
    WithdrawError::Oplog(OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current: Some(Oid::parse(A).unwrap()),
        new: Oid::parse(new).unwrap(),
        by: "the publish guard".to_string(),
    })
}

fn refused(lines: &[&str], owner: &str, next: &str) -> Report {
    Report {
        verb: "withdraw".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn failed(line: &str) -> Report {
    Report {
        verb: "withdraw".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn each_error_is_its_report() {
    let rows = [
        (
            WithdrawError::Squash(SquashError::RefMissing { refname: "refs/heads/main".to_string() }),
            refused(
                &["refs/heads/main does not exist; nothing was written and no ref moved"],
                "the repository's branches",
                "create refs/heads/main, then repeat the same command",
            ),
        ),
        (
            WithdrawError::Git(GitError::refusal(vec!["rev-parse".to_string()], "fatal: gitio text")),
            failed(
                "git failed while reading the repository's common dir or building the op that deletes the squash \
                 ref",
            ),
        ),
        (
            WithdrawError::Oplog(OplogError::Malformed { line: Some(3), reason: "oplog text".to_string() }),
            failed("the op log could not be read or written"),
        ),
        (
            WithdrawError::Oplog(OplogError::Git(GitError {
                args: vec!["update-ref".to_string(), "--stdin".to_string()],
                code: Some(128),
                stderr: "fatal: cannot lock ref 'refs/heads/x'\n".to_string(),
            })),
            Report {
                lines: vec![
                    "git failed inside the op log".to_string(),
                    "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/x'".to_string(),
                ],
                ..failed("")
            },
        ),
        (
            protected(B),
            refused(
                &["refs/heads/main is protected by the publish guard: moving it from \
                   1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a \
                   fast-forward, so nothing moved"],
                "whoever publishes this repository",
                "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat",
            ),
        ),
        (
            protected(&"0".repeat(40)),
            refused(
                &["refs/heads/main is protected by the publish guard: deleting it is refused"],
                "whoever publishes this repository",
                "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat",
            ),
        ),
        (
            WithdrawError::State(LandingStateError::Read {
                path: PathBuf::from("/r/.git/wuji/landing.json"),
                source: std::io::Error::other("disk gone"),
            }),
            failed("reading /r/.git/wuji/landing.json failed"),
        ),
        (
            WithdrawError::Published {
                zone: "core".to_string(),
                commit: Oid::parse(A).unwrap(),
                origin: Oid::parse(B).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of zone core is already in origin (at \
                     2222222222222222222222222222222222222222): it was published and cannot be withdrawn",
                    "nothing was moved",
                ],
                "the squash ref",
                "commit new work on zone core, then ccwuji squash core --actor <name> starts a new change",
            ),
        ),
        (
            WithdrawError::Landing {
                zone: "core".to_string(),
                commit: Oid::parse(A).unwrap(),
                change_id: ChangeId::parse(CHANGE).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of zone core is the landing in flight (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be withdrawn",
                    "nothing was moved",
                ],
                "the landing in flight",
                "ccwuji back-out --actor <name>, then ccwuji withdraw core --actor <name>",
            ),
        ),
        (
            WithdrawError::Published {
                zone: "my zone".to_string(),
                commit: Oid::parse(A).unwrap(),
                origin: Oid::parse(B).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of zone my zone is already in origin (at \
                     2222222222222222222222222222222222222222): it was published and cannot be withdrawn",
                    "nothing was moved",
                ],
                "the squash ref",
                "commit new work on zone my zone, then ccwuji squash 'my zone' --actor <name> starts a new change",
            ),
        ),
        (
            WithdrawError::Landing {
                zone: "my zone".to_string(),
                commit: Oid::parse(A).unwrap(),
                change_id: ChangeId::parse(CHANGE).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of zone my zone is the landing in flight (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be withdrawn",
                    "nothing was moved",
                ],
                "the landing in flight",
                "ccwuji back-out --actor <name>, then ccwuji withdraw 'my zone' --actor <name>",
            ),
        ),
        (
            WithdrawError::OpFailed(record(OpPhase::Failed)),
            refused(
                &["op op-7 moved nothing: the squash ref was not at its expected value"],
                "the squash ref",
                "repeat the same command; it reads the refs afresh",
            ),
        ),
        (
            WithdrawError::OpRepeated(record(OpPhase::Done)),
            refused(
                &["op key land-withdraw:refs/wuji/squash/core:op-7 is already done in the op log, so nothing moved"],
                "the op log",
                "repeat the same command",
            ),
        ),
    ];
    for (error, expected) in rows {
        let mut report = withdraw_error_report("withdraw", None, &error);
        report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(report, expected, "{error:?}");
    }
}

#[test]
fn each_refusal_for_a_request_is_its_report() {
    let rows = [
        (
            "core",
            "task",
            WithdrawError::Published {
                zone: "core".to_string(),
                commit: Oid::parse(A).unwrap(),
                origin: Oid::parse(B).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of core/task is already in origin (at \
                     2222222222222222222222222222222222222222): it was published and cannot be withdrawn",
                    "nothing was moved",
                ],
                "the request squash ref",
                "commit new work in request task, then ccwuji squash core --only task --actor <name> starts a new \
                 change",
            ),
        ),
        (
            "core",
            "task",
            WithdrawError::Landing {
                zone: "core".to_string(),
                commit: Oid::parse(A).unwrap(),
                change_id: ChangeId::parse(CHANGE).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of core/task is the landing in flight (change \
                     kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be withdrawn",
                    "nothing was moved",
                ],
                "the landing in flight",
                "ccwuji back-out --actor <name>, then ccwuji withdraw core --only task --actor <name>",
            ),
        ),
        (
            "my zone",
            "my task",
            WithdrawError::Published {
                zone: "my zone".to_string(),
                commit: Oid::parse(A).unwrap(),
                origin: Oid::parse(B).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of my zone/my task is already in origin (at \
                     2222222222222222222222222222222222222222): it was published and cannot be withdrawn",
                    "nothing was moved",
                ],
                "the request squash ref",
                "commit new work in request my task, then ccwuji squash 'my zone' --only 'my task' --actor <name> \
                 starts a new change",
            ),
        ),
        (
            "my zone",
            "my task",
            WithdrawError::Landing {
                zone: "my zone".to_string(),
                commit: Oid::parse(A).unwrap(),
                change_id: ChangeId::parse(CHANGE).unwrap(),
            },
            refused(
                &[
                    "squash 1111111111111111111111111111111111111111 of my zone/my task is the landing in flight \
                     (change kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be withdrawn",
                    "nothing was moved",
                ],
                "the landing in flight",
                "ccwuji back-out --actor <name>, then ccwuji withdraw 'my zone' --only 'my task' --actor <name>",
            ),
        ),
    ];
    for (zone, request, error, expected) in rows {
        let mut report = withdraw_error_report("withdraw", Some(request), &error);
        report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(report, expected, "{zone}/{request} {error:?}");
    }
}
