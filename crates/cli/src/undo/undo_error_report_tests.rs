// codechi:test rit
//! undo_error_report: every OplogError arm in the cli's own words, never oplog's or git's Display. A ref
//! moved since is refused naming the op, the ref and the op and actor that moved it, or that it moved outside
//! Wuji; a protected ref is refused; an open op with its refs half moved is refused, its next in words naming the
//! op; an evidence record, which is never moved, is refused naming it; a held op log lock is busy naming its
//! holder; every other arm is a failure, a step's refusal (which undo never receives) saying whose it is. The
//! snapshot is taken before oplog's undo, so a refusal or a held lock says it is kept. every_arm's match has no
//! wildcard, so a new OplogError variant breaks this file's build until its row is added.

use std::io;
use std::path::PathBuf;

use wuji_types::{GitError, LockError, LockRecord, Oid, OplogError, RefMove};

use super::undo_error_report;
use verbs::report::{ExitCode, Holder, OutValue, Report};

const REQ: &str = "refs/heads/req/a/r1";
const KEPT: &str = "nothing was undone; the snapshot taken first is kept";

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

fn refused(lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn failed(line: &str) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

fn moved_since(moved_by: Option<(&str, &str)>) -> OplogError {
    OplogError::MovedSince {
        op_id: "op-7".to_string(),
        refname: REQ.to_string(),
        left: Some(oid('c')),
        actual: Some(oid('d')),
        moved_by: moved_by.map(|(op, actor)| (op.to_string(), actor.to_string())),
    }
}

fn malformed_at_line() -> OplogError {
    OplogError::Malformed { line: Some(3), reason: "reason text 3317".to_string() }
}

fn malformed_data() -> OplogError {
    OplogError::Malformed { line: None, reason: "reason text 3317".to_string() }
}

fn io_error() -> OplogError {
    OplogError::Io { path: PathBuf::from("/r/.git/wuji/oplog.jsonl"), source: io::Error::other("disk text 4431") }
}

fn git_error() -> OplogError {
    OplogError::Git(GitError::refusal(vec!["update-ref".to_string()], "fatal: gitio text 5521"))
}

fn mixed() -> OplogError {
    OplogError::Mixed {
        op_id: "op-5".to_string(),
        key: "undo:op-4".to_string(),
        refs: vec![(RefMove { refname: REQ.to_string(), old: Some(oid('b')), new: oid('c') }, Some(oid('d')))],
    }
}

fn bad_move() -> OplogError {
    OplogError::BadMove { refname: "refs/heads/bad..name".to_string(), reason: "reason text 6623".to_string() }
}

fn protected() -> OplogError {
    OplogError::Protected {
        refname: REQ.to_string(),
        current: Some(oid('d')),
        new: oid('b'),
        by: "agent-b".to_string(),
    }
}

fn nothing_to_undo() -> OplogError {
    OplogError::NothingToUndo { refs: vec![REQ.to_string(), "refs/wuji/snap/a/r1".to_string()] }
}

fn unknown_op() -> OplogError {
    OplogError::UnknownOp { op_id: "op-3".to_string() }
}

fn value_unknown() -> OplogError {
    OplogError::ValueUnknown { op_id: "op-3".to_string(), refname: REQ.to_string() }
}

fn not_open() -> OplogError {
    OplogError::NotOpen { op_id: "op-3".to_string() }
}

fn evidence_record() -> OplogError {
    OplogError::EvidenceRecord { refname: format!("refs/wuji/evidence/{}/approval", "a".repeat(40)) }
}

fn step_refused() -> OplogError {
    OplogError::StepRefused { why: "step text 7741".to_string() }
}

fn held_lock() -> OplogError {
    OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    })
}

/// One error per arm. The match names every OplogError variant with no wildcard, so a variant oplog adds fails to
/// compile here until its error is added to the list.
fn every_arm() -> Vec<OplogError> {
    let errors = vec![
        malformed_at_line(),
        io_error(),
        git_error(),
        mixed(),
        bad_move(),
        protected(),
        nothing_to_undo(),
        moved_since(Some(("op-9", "a/other"))),
        unknown_op(),
        value_unknown(),
        not_open(),
        evidence_record(),
        step_refused(),
        held_lock(),
    ];
    for error in &errors {
        match error {
            OplogError::Malformed { .. }
            | OplogError::Io { .. }
            | OplogError::Git(_)
            | OplogError::Mixed { .. }
            | OplogError::BadMove { .. }
            | OplogError::Protected { .. }
            | OplogError::NothingToUndo { .. }
            | OplogError::MovedSince { .. }
            | OplogError::UnknownOp { .. }
            | OplogError::ValueUnknown { .. }
            | OplogError::NotOpen { .. }
            | OplogError::EvidenceRecord { .. }
            | OplogError::StepRefused { .. }
            | OplogError::Lock(_) => {}
        }
    }
    errors
}

#[test]
fn a_ref_moved_since_by_a_logged_op_is_refused_naming_that_op_and_its_actor() {
    assert_eq!(
        undo_error_report(&moved_since(Some(("op-9", "a/other"))), Holder::Request),
        refused(
            &["op op-7 cannot be undone: refs/heads/req/a/r1 moved since, by op op-9 of a/other", KEPT],
            Some("a/other"),
            "ask the zone's coordinator about refs/heads/req/a/r1",
        )
    );
}

#[test]
fn a_ref_moved_since_outside_wuji_is_refused_saying_so() {
    for (holder, next) in [
        (Holder::Request, "ask the zone's coordinator about refs/heads/req/a/r1"),
        (Holder::Checkout, "ask whoever made this checkout about refs/heads/req/a/r1"),
    ] {
        assert_eq!(
            undo_error_report(&moved_since(None), holder),
            refused(&["op op-7 cannot be undone: refs/heads/req/a/r1 moved since, outside Wuji", KEPT], None, next),
            "{holder:?}"
        );
    }
}

#[test]
fn a_protected_ref_is_refused_to_its_protector() {
    assert_eq!(
        undo_error_report(&protected(), Holder::Request),
        refused(
            &["refs/heads/req/a/r1 is protected by agent-b, and the undo is not a fast-forward of it", KEPT],
            Some("agent-b"),
            "ask agent-b about refs/heads/req/a/r1",
        )
    );
}

#[test]
fn a_malformed_line_is_a_failure_naming_the_line() {
    assert_eq!(
        undo_error_report(&malformed_at_line(), Holder::Request),
        failed("line 3 of the op log is not a record Wuji wrote")
    );
}

#[test]
fn malformed_data_is_a_failure() {
    assert_eq!(
        undo_error_report(&malformed_data(), Holder::Request),
        failed("the op log holds data Wuji did not write")
    );
}

#[test]
fn an_io_error_is_a_failure_naming_the_path() {
    assert_eq!(
        undo_error_report(&io_error(), Holder::Request),
        failed("the op log at /r/.git/wuji/oplog.jsonl could not be read or written")
    );
}

#[test]
fn a_git_error_is_a_failure() {
    assert_eq!(undo_error_report(&git_error(), Holder::Request), failed("git failed while undoing"));
}

#[test]
fn an_open_half_moved_op_is_refused_naming_it_and_its_first_ref_for_the_coordinator() {
    assert_eq!(
        undo_error_report(&mixed(), Holder::Request),
        refused(
            &["op op-5 is open with its refs neither all moved nor all unmoved", KEPT],
            None,
            "ask the zone's coordinator to settle op op-5 on refs/heads/req/a/r1",
        )
    );
}

#[test]
fn a_bad_move_is_a_failure_naming_the_ref() {
    assert_eq!(
        undo_error_report(&bad_move(), Holder::Request),
        failed("the undo would move refs/heads/bad..name, which is not a ref name git accepts")
    );
}

#[test]
fn nothing_to_undo_from_oplog_is_a_failure_naming_the_refs() {
    assert_eq!(
        undo_error_report(&nothing_to_undo(), Holder::Request),
        failed("the op log holds no done op that moved refs/heads/req/a/r1, refs/wuji/snap/a/r1")
    );
}

#[test]
fn an_unknown_op_is_a_failure_naming_it() {
    assert_eq!(undo_error_report(&unknown_op(), Holder::Request), failed("op op-3 is not in the op log"));
}

#[test]
fn an_unknown_value_is_a_failure_naming_the_op_and_ref() {
    assert_eq!(
        undo_error_report(&value_unknown(), Holder::Request),
        failed("the value of refs/heads/req/a/r1 as of op op-3 is unknown")
    );
}

#[test]
fn an_evidence_record_is_refused_since_it_is_never_moved() {
    let refname = "refs/wuji/evidence/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/approval";
    assert_eq!(
        undo_error_report(&evidence_record(), Holder::Request),
        refused(
            &[&format!("{refname} is an evidence record, which is never moved"), KEPT],
            None,
            &format!("leave {refname} as it is; ask the zone's coordinator if the op must still be undone"),
        )
    );
}

#[test]
fn a_close_of_an_op_not_open_is_a_failure_naming_it() {
    assert_eq!(undo_error_report(&not_open(), Holder::Request), failed("op op-3 has no open intent in the op log"));
}

#[test]
fn a_step_refused_is_a_failure_saying_its_step_refused_and_why() {
    assert_eq!(undo_error_report(&step_refused(), Holder::Request), failed("refused by its step: step text 7741"));
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder_and_keeping_the_snapshot() {
    let error = held_lock();
    let report = undo_error_report(&error, Holder::Request);
    assert_eq!(
        report,
        Report {
            verb: "undo".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                 1763100000 (unix seconds); the undo did not run"
                    .to_string(),
                KEPT.to_string(),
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
    assert!(!format!("{report:?}").contains(&error.to_string()));
}

#[test]
fn no_arm_prints_an_inner_errors_text_or_oplogs_display() {
    for error in every_arm().iter().chain([malformed_data(), moved_since(None)].iter()) {
        let printed = format!("{:?}", undo_error_report(error, Holder::Request));
        for inner in [
            "3317",
            "4431",
            "5521",
            "6623",
            "Wuji did not write it, so check what did",
            "check that path's folder and its permissions",
            "close the op by hand",
            "fix the op's moves and run again",
            "move it only to a commit that has",
            "check the ref names with ccwuji log",
            "undo op op-9 first",
            "find the op id with ccwuji log",
            "name only refs Wuji has moved",
            "find the intent line",
            "the op log's lock",
        ] {
            assert!(!printed.contains(inner), "{inner:?} in {printed}");
        }
    }
}
