// codechi:test rit
//! snapshot_error_report: every SnapshotError arm under the verb "snapshot", in the cli's own words. An unborn or
//! detached HEAD and a path that is not UTF-8 are refusals (exit 3) with a next in words; a moved snapshot ref is busy
//! (exit 4), as is a held op log lock, naming its holder; a repeated op is already done (exit 0); every other arm is
//! a failure (exit 5) naming what happened. No arm here prints an inner error's Display (gitio's, oplog's, io's).

use std::path::PathBuf;

use wuji_types::{
    ChangeIdError, GitError, LockError, LockRecord, Oid, OpPhase, OpRecord, OpResult, OplogError, SnapshotError,
    WujiTrailerError, WUJI_CHANGE_ID_KEY,
};

use super::snapshot_error_report;
use verbs::report::{ExitCode, Holder, OutValue, Report};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const NEXT_HEAD: &str = "check out the request's branch in the folder, then repeat the same command";

fn oid() -> Oid {
    Oid::parse(HEAD).expect("a valid oid")
}

fn git_error() -> GitError {
    GitError {
        args: vec!["write-tree".to_string()],
        code: Some(128),
        stderr: "fatal: gitio text 5521".to_string(),
    }
}

fn record(result: Option<OpResult>) -> OpRecord {
    OpRecord {
        op_id: "op-1".to_string(),
        key: "snapshot-0011223344556677".to_string(),
        kind: "snapshot".to_string(),
        actor: "harness".to_string(),
        reason: "end of turn".to_string(),
        at: 1_763_100_000,
        phase: OpPhase::Failed,
        moves: Vec::new(),
        result,
    }
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "snapshot".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn failed(what: &str) -> Report {
    report(ExitCode::Failure, "failed", &[what], None, "repeat the same command")
}

#[test]
fn an_unborn_head_is_refused_naming_the_folder() {
    let rows = [
        (Holder::Request, NEXT_HEAD),
        (Holder::Checkout, "check out the checkout's branch in the folder, then repeat the same command"),
    ];
    for (holder, next) in rows {
        assert_eq!(
            snapshot_error_report(&SnapshotError::UnbornHead { folder: PathBuf::from("/w/a-r1") }, holder, None),
            report(
                ExitCode::Refused,
                "refused",
                &["HEAD of the folder /w/a-r1 has no commit", "nothing was snapshotted"],
                Some("the folder's HEAD"),
                next,
            ),
            "{holder:?}"
        );
    }
}

#[test]
fn a_detached_head_is_refused_naming_the_folder() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::DetachedHead { folder: PathBuf::from("/w/a-r1") }, Holder::Request, None),
        report(
            ExitCode::Refused,
            "refused",
            &["HEAD of the folder /w/a-r1 names no branch", "nothing was snapshotted"],
            Some("the folder's HEAD"),
            NEXT_HEAD,
        )
    );
}

#[test]
fn a_path_that_is_not_utf8_is_refused_naming_the_file() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::PathNotUtf8 { path: PathBuf::from("data/big.bin") }, Holder::Request, None),
        report(
            ExitCode::Refused,
            "refused",
            &["the refused file \"data/big.bin\" has a name that is not UTF-8, so it cannot be passed to git; nothing \
               was snapshotted"],
            Some("the file data/big.bin"),
            "rename the file to a UTF-8 name, then repeat the same command",
        )
    );
}

#[test]
fn a_moved_snapshot_ref_is_busy_and_nothing_moved() {
    let stale = OpResult::Stale { refname: "refs/wuji/snap/core/fix-1".to_string(), actual: Some(oid()) };
    assert_eq!(
        snapshot_error_report(&SnapshotError::RefMoved(record(Some(stale))), Holder::Request, None),
        report(
            ExitCode::Busy,
            "busy",
            &["the snapshot ref refs/wuji/snap/core/fix-1 moved while snapshot ran; nothing moved"],
            None,
            "repeat the same command later",
        )
    );
}

#[test]
fn a_moved_snapshot_ref_without_a_stale_result_is_busy() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::RefMoved(record(None)), Holder::Request, None),
        report(
            ExitCode::Busy,
            "busy",
            &["the snapshot ref moved while snapshot ran; nothing moved"],
            None,
            "repeat the same command later",
        )
    );
}

#[test]
fn a_repeated_op_is_already_done() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::OpRepeated(record(Some(OpResult::Moved))), Holder::Request, None),
        report(ExitCode::Done, "already-done", &["this snapshot was already done"], None, "nothing to do")
    );
}

#[test]
fn a_bad_target_is_a_failure_with_its_reason() {
    let error = SnapshotError::BadTarget { reason: "the zone \"..\" cannot name a ref".to_string() };
    assert_eq!(
        snapshot_error_report(&error, Holder::Request, None),
        failed("the snapshot ref cannot be named: the zone \"..\" cannot name a ref")
    );
}

#[test]
fn git_is_a_failure_in_the_clis_words() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::Git(git_error()), Holder::Request, None),
        failed("git failed while snapshotting the folder")
    );
    let signing = GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let unsigned = snapshot_error_report(&SnapshotError::Git(signing), Holder::Request, None);
    assert_eq!(unsigned.verb, "snapshot");
    assert_eq!(unsigned.outcome, "signing-failed");
    assert_eq!(
        unsigned.next,
        "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
         \u{FDD3}"
    );
}

#[test]
fn oplog_is_a_failure_in_the_clis_words() {
    let error = SnapshotError::Oplog(OplogError::Malformed { line: None, reason: "no op_id".to_string() });
    assert_eq!(snapshot_error_report(&error, Holder::Request, None), failed("the op log could not be read or written"));
}

#[test]
fn a_file_size_error_is_a_failure_naming_the_file() {
    let error = SnapshotError::FileSize {
        path: PathBuf::from("data/loop"),
        error: std::io::Error::other("too many levels of symbolic links"),
    };
    assert_eq!(snapshot_error_report(&error, Holder::Request, None), failed("the size of data/loop could not be read"));
}

#[test]
fn a_cap_mismatch_is_a_failure_naming_the_paths() {
    let error = SnapshotError::CapMismatch { paths: vec![PathBuf::from("a/x.bin"), PathBuf::from("b/y.log")] };
    assert_eq!(
        snapshot_error_report(&error, Holder::Request, None),
        failed(
            "the capped tree did not differ from the full tree by the refused files only: a/x.bin, b/y.log; \
             git read an exclude differently than intended, or the folder changed while snapshot ran"
        )
    );
}

#[test]
fn an_index_not_set_is_a_failure_naming_the_commit() {
    let error = SnapshotError::IndexNotSet { commit: oid(), error: git_error() };
    assert_eq!(
        snapshot_error_report(&error, Holder::Request, None),
        failed("commit 0123456789abcdef0123456789abcdef01234567 was written but the folder's index was not set")
    );
}

#[test]
fn a_trailers_error_is_a_failure_in_the_clis_words() {
    let error = SnapshotError::Trailers(WujiTrailerError::Git(git_error()));
    assert_eq!(snapshot_error_report(&error, Holder::Request, None), failed("HEAD's Wuji trailers could not be read"));
}

#[test]
fn a_change_id_error_is_a_failure_in_the_clis_words() {
    let error =
        SnapshotError::ChangeId(ChangeIdError::Malformed { text: "abc".to_string(), reason: "too short".to_string() });
    assert_eq!(snapshot_error_report(&error, Holder::Request, None), failed("a new change ID could not be drawn"));
}

#[test]
fn a_bad_sentence_is_a_failure_naming_its_reason() {
    let error = SnapshotError::BadSentence { reason: "the sentence is empty".to_string() };
    assert_eq!(snapshot_error_report(&error, Holder::Request, None), failed("the sentence was refused: the sentence is empty"));
}

#[test]
fn a_head_without_a_change_id_is_a_failure_naming_the_commit() {
    assert_eq!(
        snapshot_error_report(&SnapshotError::ChangeIdMissing { head: oid() }, Holder::Request, None),
        failed(&format!("HEAD 0123456789abcdef0123456789abcdef01234567 carries no {WUJI_CHANGE_ID_KEY}"))
    );
}

#[test]
fn a_moved_branch_is_a_failure_naming_what_happened() {
    let stale = OpResult::Stale { refname: "refs/heads/a/r1".to_string(), actual: Some(oid()) };
    assert_eq!(
        snapshot_error_report(&SnapshotError::BranchMoved(record(Some(stale))), Holder::Request, None),
        failed("the folder's branch moved while snapshot ran")
    );
}

#[test]
fn no_arm_prints_an_inner_errors_display() {
    let errors = [
        SnapshotError::Git(git_error()),
        SnapshotError::IndexNotSet { commit: oid(), error: git_error() },
        SnapshotError::Trailers(WujiTrailerError::Git(git_error())),
        SnapshotError::Oplog(OplogError::Malformed { line: None, reason: "no op_id".to_string() }),
        SnapshotError::ChangeId(ChangeIdError::Malformed { text: "abc".to_string(), reason: "too short".to_string() }),
        SnapshotError::FileSize { path: PathBuf::from("data/loop"), error: std::io::Error::other("io text 7731") },
    ];
    for error in errors {
        let printed = format!("{:?}", snapshot_error_report(&error, Holder::Request, None));
        for inner in ["5521", "write-tree", "malformed op data", "too short", "7731"] {
            assert!(!printed.contains(inner), "{inner} in {printed}");
        }
    }
}

#[test]
fn every_report_is_under_the_verb_snapshot() {
    let errors = [
        SnapshotError::UnbornHead { folder: PathBuf::from("/w") },
        SnapshotError::RefMoved(record(None)),
        SnapshotError::OpRepeated(record(None)),
        SnapshotError::Git(git_error()),
    ];
    for error in errors {
        assert_eq!(snapshot_error_report(&error, Holder::Request, None).verb, "snapshot");
    }
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let oplog = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let shown = oplog.to_string();
    let report = snapshot_error_report(&SnapshotError::Oplog(oplog), Holder::Request, None);
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("snapshot", ExitCode::Busy, "busy"));
    assert_eq!(report.owner.as_deref(), Some("pid 4242 on build-7"));
    assert_eq!(report.next, "repeat the same command later");
    assert_eq!(
        report.fields,
        vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ]
    );
    assert!(!format!("{report:?}").contains(&shown), "{report:?}");
}
