// codechi:test rit
//! restore_error_report: the op log's restore refusals are exit 3 with a next step that runs now; a held op log lock
//! is busy (exit 4) naming its holder; anything else is a failure (exit 5). The error's text is passed in, so no
//! oplog code runs here.

use std::path::PathBuf;

use wuji_types::{LockError, LockRecord, Oid, OplogError};

use super::restore_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

fn refused(line: &str, owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "restore".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line.to_string()],
        owner: owner.map(ToString::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn an_unknown_op_points_at_ccwuji_log() {
    let error = OplogError::UnknownOp { op_id: "op-9".to_string() };
    assert_eq!(restore_error_report(&error, "op op-9 unknown"), refused("op op-9 unknown", None, "ccwuji log"));
}

#[test]
fn an_unknown_value_points_at_the_refs_log() {
    let error = OplogError::ValueUnknown { op_id: "op-9".to_string(), refname: "refs/heads/zone/core".to_string() };
    assert_eq!(
        restore_error_report(&error, "value unknown"),
        refused("value unknown", None, "ccwuji log --ref refs/heads/zone/core")
    );
    let spaced = OplogError::ValueUnknown { op_id: "op-9".to_string(), refname: "refs/heads/my zone".to_string() };
    let next = restore_error_report(&spaced, "value unknown").next;
    assert_eq!(fill_next_words(&next, |word| shell_word_for(word, false)), "ccwuji log --ref 'refs/heads/my zone'");
}

#[test]
fn a_bad_move_names_the_ref_to_fix() {
    let error = OplogError::BadMove { refname: "refs/heads/req/core/a..b".to_string(), reason: "bad".to_string() };
    assert_eq!(
        restore_error_report(&error, "bad move"),
        refused("bad move", None, "name \"refs/heads/req/core/a..b\" by its full, valid ref name, then repeat")
    );
}

#[test]
fn a_protected_ref_is_owned_by_its_protector() {
    let error = OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current: Some(Oid::parse(&"a".repeat(40)).expect("a valid oid")),
        new: Oid::parse(&"b".repeat(40)).expect("a valid oid"),
        by: "the landing".to_string(),
    };
    assert_eq!(
        restore_error_report(&error, "protected"),
        refused(
            "protected",
            Some("the landing"),
            "restore without refs/heads/main, or ask the landing, which protects it"
        )
    );
}

#[test]
fn an_evidence_record_is_refused_naming_it() {
    let refname = format!("refs/wuji/evidence/{}/approval", "a".repeat(40));
    let error = OplogError::EvidenceRecord { refname: refname.clone() };
    let text = format!("{refname} is an evidence record, which is never moved");
    assert_eq!(
        restore_error_report(&error, &text),
        refused(&text, None, &format!("restore without {refname}: an evidence record is never moved"))
    );
}

#[test]
fn any_other_error_is_a_failure() {
    let error =
        OplogError::Io { path: PathBuf::from("/r/.git/wuji/oplog.jsonl"), source: std::io::Error::other("x") };
    let report = restore_error_report(&error, "the disk failed");
    assert_eq!(report.exit, ExitCode::Failure);
    assert_eq!(report.outcome, "failed");
    assert_eq!(report.lines[0], "the disk failed");
    assert_eq!(report.next, "repeat the same command");
}

fn held_lock() -> OplogError {
    OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    })
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let error = held_lock();
    let report = restore_error_report(&error, &error.to_string());
    assert_eq!(
        report,
        Report {
            verb: "restore".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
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
    assert!(!format!("{report:?}").contains(&error.to_string()));
}
