// codechi:test rit
//! squash_error_report: every SquashError variant in the cli's own words, none of land's, gitio's or oplog's
//! Display texts; an op log git failure names git's args, exit code and first stderr line. A held op log lock is busy
//! naming its holder and that the new squash commit was written but no ref moved.

use std::path::PathBuf;

use gitio::{GitError, Oid};
use land::SquashError;
use oplog::{
    ChangeIdError, LockError, LockRecord, OpPhase, OpRecord, OpResult, OplogError, WujiTrailerError, WUJI_CHANGE_ID_KEY,
    WUJI_SQUASH_OF_KEY,
};

use super::{ref_missing_refusal, squash_error_report};
use crate::report::{ExitCode, OutValue, Report};

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash:refs/wuji/squash/a:op-7".to_string(),
        kind: "land-squash".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn refused(line: &str, owner: &str, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line.to_string()],
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn failed(line: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn git_is_a_failure_in_the_clis_words() {
    let error = SquashError::Git(GitError::refusal(vec!["merge-base".to_string()], "fatal: gitio text"));
    assert_eq!(
        squash_error_report("squash", &error),
        failed("git failed while reading the branches or writing the squash commit")
    );
    let signing = SquashError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"));
    let report = squash_error_report("squash", &signing);
    assert_eq!(report.verb, "squash");
    assert_eq!(
        (report.outcome.as_str(), report.next.as_str()),
        (
            "signing-failed",
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
             \u{FDD3}"
        )
    );
}

#[test]
fn oplog_is_a_failure_in_the_clis_words() {
    let error = SquashError::Oplog(OplogError::Malformed { line: Some(3), reason: "oplog text".to_string() });
    assert_eq!(squash_error_report("squash", &error), failed("the op log could not be read or written"));
    let error = SquashError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code: Some(128),
        stderr: "fatal: cannot lock ref 'refs/heads/x'\n".to_string(),
    }));
    let lines = vec![
        "git failed inside the op log".to_string(),
        "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/x'".to_string(),
    ];
    assert_eq!(squash_error_report("squash", &error), Report { lines, ..failed("") });
}

#[test]
fn trailers_is_a_failure_in_the_clis_words() {
    let error = SquashError::Trailers(WujiTrailerError::Git(GitError::refusal(Vec::new(), "trailer text")));
    assert_eq!(
        squash_error_report("squash", &error),
        failed("the Wuji trailers of a squash or zone commit could not be read")
    );
}

#[test]
fn a_bad_change_id_is_refused_with_the_next_step_in_words() {
    let error = SquashError::ChangeId(ChangeIdError::Malformed { text: "abc".to_string(), reason: "r".to_string() });
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            &format!("a zone commit carries a malformed {WUJI_CHANGE_ID_KEY}, or no new change ID could be drawn"),
            "the zone branch's commits",
            &format!(
                "read the zone's {WUJI_CHANGE_ID_KEY} trailers with git log, mend the malformed one through a request, \
                 then repeat the same command"
            ),
        )
    );
}

/// The words are ref_missing_refusal's (ref_missing_refusal_tests); this proves the arm answers with them.
#[test]
fn a_missing_ref_is_ref_missing_refusal() {
    let error = SquashError::RefMissing { refname: "refs/heads/zone/b".to_string() };
    assert_eq!(squash_error_report("squash", &error), ref_missing_refusal("squash", "refs/heads/zone/b"));
}

#[test]
fn a_missing_attribute_source_is_refused_naming_the_commit() {
    let error = SquashError::AttrSourceMissing { commit: oid(A) };
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            "commit 1111111111111111111111111111111111111111, the merge's attribute source, does not exist; nothing \
             was written",
            "the repository's objects",
            "fetch or restore commit 1111111111111111111111111111111111111111, then repeat the same command",
        )
    );
}

#[test]
fn unrelated_histories_are_refused_naming_both_tips() {
    let error = SquashError::Unrelated { origin: oid(A), source: oid(B) };
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            "the zone tip 2222222222222222222222222222222222222222 shares no history with origin \
             1111111111111111111111111111111111111111; nothing was squashed",
            "the zone branch",
            "rebuild the zone branch from origin, then repeat the same command",
        )
    );
}

#[test]
fn a_failed_op_is_refused_naming_its_op_id() {
    let error = SquashError::OpFailed(record(OpPhase::Failed));
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            "op op-7 moved nothing: the squash ref was not at its expected value",
            "the squash ref",
            "repeat the same command; it reads the refs afresh",
        )
    );
}

#[test]
fn a_repeated_op_is_refused_naming_its_key() {
    let error = SquashError::OpRepeated(record(OpPhase::Done));
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            "op key land-squash:refs/wuji/squash/a:op-7 is already done in the op log, so nothing moved",
            "the op log",
            "repeat the same command",
        )
    );
}

#[test]
fn a_missing_trailer_is_refused_naming_the_commit_and_trailer() {
    let error = SquashError::TrailerMissing { commit: oid(A), trailer: WUJI_CHANGE_ID_KEY.to_string() };
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            &format!(
                "commit 1111111111111111111111111111111111111111 carries no {WUJI_CHANGE_ID_KEY} trailer, so it is \
                 not a squash Wuji wrote"
            ),
            "the commit 1111111111111111111111111111111111111111",
            "name the commit at refs/wuji/squash/<zone> or refs/wuji/request-squash/<zone>/<request>, or make the \
             squash again: ccwuji squash <zone> --actor <name>",
        )
    );
}

#[test]
fn a_malformed_trailer_is_refused_quoting_its_value() {
    let error = SquashError::TrailerMalformed {
        commit: oid(B),
        trailer: WUJI_SQUASH_OF_KEY.to_string(),
        value: "not an id".to_string(),
    };
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            &format!(
                "commit 2222222222222222222222222222222222222222's {WUJI_SQUASH_OF_KEY} trailer holds \"not an id\", \
                 which is not a change ID or a commit id"
            ),
            "the commit 2222222222222222222222222222222222222222",
            "make the squash again: ccwuji squash <zone> --actor <name>",
        )
    );
}

#[test]
fn malformed_request_lines_are_refused_naming_the_commit() {
    let error = SquashError::RequestsMalformed { commit: oid(A) };
    assert_eq!(
        squash_error_report("squash", &error),
        refused(
            "commit 1111111111111111111111111111111111111111's message does not list its requests as squash reads \
             them: one \"- <request>: ...\" line each in the paragraph before the trailers, as many as a \"<zone>: \
             <n> requests\" subject counts",
            "the commit 1111111111111111111111111111111111111111",
            "make the squash again: ccwuji squash <zone> --actor <name>",
        )
    );
}

#[test]
fn the_verb_given_is_the_reports_verb() {
    let error = SquashError::RefMissing { refname: "refs/heads/main".to_string() };
    assert_eq!(squash_error_report("publish", &error).verb, "publish");
}

#[test]
fn a_protected_ref_is_refused_naming_the_ref_and_its_protector() {
    let protected = |new: &str| SquashError::Oplog(OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current: Some(oid(A)),
        new: oid(new),
        by: "the publish guard".to_string(),
    });
    let next = "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat";
    let owner = "whoever publishes this repository";
    assert_eq!(
        squash_error_report("squash", &protected(B)),
        refused(
            "refs/heads/main is protected by the publish guard: moving it from \
             1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a \
             fast-forward, so nothing moved",
            owner,
            next,
        )
    );
    assert_eq!(
        squash_error_report("squash", &protected(&"0".repeat(40))),
        refused("refs/heads/main is protected by the publish guard: deleting it is refused", owner, next)
    );
}

#[test]
fn a_held_op_log_lock_is_busy_naming_the_squash_commit_written_and_no_ref_moved() {
    let error = SquashError::Oplog(OplogError::Lock(LockError::Held {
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
        squash_error_report("squash", &error),
        Report {
            verb: "squash".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                         1763100000 (unix seconds); the new squash commit was written; no ref moved"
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
}
