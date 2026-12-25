// codechi:test rit
//! join_refusal_report: each refusal the caller can act on is exit 3 with its owner and next step; a held op log lock
//! is busy (exit 4) naming its holder; the rest are failures. The expected lines are join's own refusal texts; the
//! Protected line wraps oplog's text, pinned by prefix.
//! Unit tests: the errors are built as data; their lines come from join's exported, pure Display impls,
//! and report::failure_report is used directly.

use std::io::{Error, ErrorKind};
use std::path::PathBuf;

use wuji_types::{JoinError, JoinRunError, LockError, LockRecord, Oid, OplogError};

use super::join_refusal_report;
use verbs::report::{ExitCode, OutValue, Report};

const COMMIT: &str = "1111111111111111111111111111111111111111";

fn refused(line: &str, owner: &str, next: &str) -> Report {
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line.to_string()],
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn replay(error: JoinError) -> JoinRunError {
    JoinRunError::Replay(error)
}

fn oid() -> Oid {
    Oid::parse(COMMIT).unwrap()
}

#[test]
fn a_protected_zone_move_is_the_zone_coordinators() {
    let error = JoinRunError::Oplog(wuji_types::OplogError::Protected {
        refname: "refs/heads/zone/core".to_string(),
        current: Some(oid()),
        new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        by: "join".to_string(),
    });
    let report = join_refusal_report("join", &error, None);
    assert_eq!(report.verb, "join");
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "refused");
    assert_eq!(report.owner.as_deref(), Some("the zone's coordinator"));
    assert_eq!(report.next, "ask the zone's coordinator why refs/heads/zone/core moved, then ccwuji join");
    assert!(report.fields.is_empty());
    assert_eq!(report.lines.len(), 1);
    // Pins the line up to the ancestor clause; the tail after it is oplog's wording and is not pinned.
    assert!(
        report.lines[0].starts_with(
            "join op log: ref refs/heads/zone/core is protected by join: moving it from \
             1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a \
             fast-forward; nothing was changed; move it only to a commit that has \
             1111111111111111111111111111111111111111 as an ancestor"
        ),
        "{}",
        report.lines[0]
    );
}

#[test]
fn a_missing_zone_is_the_zone_coordinators() {
    assert_eq!(
        join_refusal_report("join", &JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()), None),
        refused(
            "zone ref refs/heads/zone/core does not exist; join does not create it: make the zone folder first",
            "the zone's coordinator",
            "have the zone made, then ccwuji join",
        )
    );
}

#[test]
fn missing_zone_puts_the_preceding_move_first() {
    assert_eq!(
        join_refusal_report(
            "join",
            &JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()),
            Some("the snapshot ref moved as the work was saved first"),
        ),
        Report {
            verb: "join".to_string(), exit: ExitCode::Refused, outcome: "refused".to_string(),
            lines: vec![
                "the snapshot ref moved as the work was saved first".to_string(),
                "zone ref refs/heads/zone/core does not exist; join does not create it: make the zone folder first".to_string(),
            ],
            owner: Some("the zone's coordinator".to_string()),
            next: "have the zone made, then ccwuji join".to_string(), fields: Vec::new(),
        }
    );
}

#[test]
fn state_write_failure_puts_the_preceding_move_first() {
    let error = JoinRunError::StateWrite {
        path: PathBuf::from("/r/.git/wuji-join.json.tmp"),
        source: Error::new(ErrorKind::PermissionDenied, "denied"),
    };
    assert_eq!(
        join_refusal_report("join", &error, Some("the snapshot ref moved as the work was saved first")),
        Report {
            verb: "join".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
            lines: vec![
                "the snapshot ref moved as the work was saved first".to_string(),
                "/r/.git/wuji-join.json.tmp: denied; wuji-join.json was not written and join moved no ref; check \
                 that folder and its permissions, then run the command again".to_string(),
            ],
            owner: None, next: "repeat the same command".to_string(), fields: Vec::new(),
        }
    );
}

#[test]
fn a_missing_request_is_this_requests() {
    assert_eq!(
        join_refusal_report("join", &JoinRunError::RequestMissing("refs/heads/req/core/fix-1".to_string()), None),
        refused(
            "request ref refs/heads/req/core/fix-1 does not exist; nothing to join",
            "this request",
            "make the request folder again, then ccwuji join",
        )
    );
}

#[test]
fn an_unrelated_request_is_cut_again() {
    let error = JoinRunError::Unrelated {
        zone_ref: "refs/heads/zone/core".to_string(),
        request_ref: "refs/heads/req/core/fix-1".to_string(),
    };
    assert_eq!(
        join_refusal_report("join", &error, None),
        refused(
            "request ref refs/heads/req/core/fix-1 shares no history with zone ref refs/heads/zone/core; join \
             refuses and moved no ref",
            "this request",
            "cut the request again from the zone",
        )
    );
}

#[test]
fn a_state_path_is_renamed() {
    assert_eq!(
        join_refusal_report("join", &JoinRunError::StatePath(PathBuf::from("src/bad-name")), None),
        refused(
            "conflicted path src/bad-name is not UTF-8, so wuji-join.json cannot record it; join moved no ref",
            "this request",
            "rename that file to a UTF-8 name, then ccwuji join",
        )
    );
}

#[test]
fn commits_replay_cannot_take_are_rewritten() {
    const NEXT: &str = "rewrite the request's commits as one-parent commits with author dates, then ccwuji join";
    assert_eq!(
        join_refusal_report("join", &replay(JoinError::MergeCommit(oid())), None),
        refused(
            "join replay: commit 1111111111111111111111111111111111111111 is a merge commit; replay takes \
             one-parent commits only; join moved no ref",
            "this request",
            NEXT,
        )
    );
    assert_eq!(
        join_refusal_report("join", &replay(JoinError::RootCommit(oid())), None),
        refused(
            "join replay: commit 1111111111111111111111111111111111111111 is a root commit; replay takes \
             one-parent commits only; join moved no ref",
            "this request",
            NEXT,
        )
    );
    assert_eq!(
        join_refusal_report("join", &replay(JoinError::EmptyAuthorDate(oid())), None),
        refused(
            "join replay: commit 1111111111111111111111111111111111111111 has an empty author date; commit_tree \
             cannot hand an empty date back unchanged; join moved no ref",
            "this request",
            NEXT,
        )
    );
}

#[test]
fn a_pause_on_a_partners_commit_is_refused_after_any_preceding_move() {
    const LINE: &str = "111111111111 is a partner's commit a bridge merge keeps, so its resolution is not replayed";
    const MOVED: &str = "the snapshot ref moved as the work was saved first";
    const NEXT: &str = "put the files the paused replay wrote back as 222222222222 has them (remove those it lacks), \
         remove its state file by hand, then ccwuji join";
    let error = replay(JoinError::PausedOffLine {
        paused: oid(),
        tip: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
    });
    for (name, moved, lines) in [("nothing moved", None, vec![LINE]), ("moved", Some(MOVED), vec![MOVED, LINE])] {
        assert_eq!(
            join_refusal_report("join", &error, moved),
            Report {
                lines: lines.into_iter().map(str::to_string).collect(),
                fields: vec![(
                    "fresh_replay".to_string(),
                    OutValue::Object(vec![
                        ("tip".to_string(), OutValue::Text("2222222222222222222222222222222222222222".to_string())),
                        ("files".to_string(), OutValue::Null),
                        ("state".to_string(), OutValue::Null),
                    ]),
                )],
                ..refused(LINE, "this request", NEXT)
            },
            "{name}"
        );
    }
}

#[test]
fn other_replay_errors_are_failures() {
    let report = join_refusal_report("join", &replay(JoinError::OntoMissing(oid())), None);
    assert_eq!(report.exit, ExitCode::Failure);
    assert_eq!(report.outcome, "failed");
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "repeat the same command");
}

#[test]
fn a_state_write_error_is_a_failure_naming_it() {
    let error = JoinRunError::StateWrite {
        path: PathBuf::from("/r/.git/wuji-join.json.tmp"),
        source: Error::new(ErrorKind::PermissionDenied, "denied"),
    };
    assert_eq!(
        join_refusal_report("join", &error, None),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "/r/.git/wuji-join.json.tmp: denied; wuji-join.json was not written and join moved no ref; check \
                 that folder and its permissions, then run the command again"
                    .to_string(),
            ],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

fn held_lock() -> OplogError {
    OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    })
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder_after_the_preceding_move() {
    let error = JoinRunError::Oplog(held_lock());
    let report = join_refusal_report("join", &error, Some("the snapshot ref moved as the work was saved first"));
    assert_eq!(
        report,
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                "the snapshot ref moved as the work was saved first".to_string(),
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                 1763100000 (unix seconds); nothing ran"
                    .to_string(),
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
    assert!(!format!("{report:?}").contains(&held_lock().to_string()));
}

#[test]
fn a_commit_that_could_not_be_signed_is_signing_failed_after_the_preceding_move() {
    let error = JoinRunError::Git(wuji_types::GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"));
    let report = join_refusal_report("folder", &error, Some("the snapshot ref moved as the work was saved first"));
    assert_eq!(report.verb, "folder");
    assert_eq!(report.outcome, "signing-failed");
    assert_eq!(report.lines[0], "the snapshot ref moved as the work was saved first");
    assert_eq!(
        report.next,
        "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
         \u{FDD3}"
    );
}
