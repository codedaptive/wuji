// codechi:test rit

use std::path::PathBuf;

use wuji_types::{
    ChangeIdError, GitError, LandError, LandingStateError, LockError, LockRecord, Oid, OpPhase, OpRecord, OpResult,
    OplogError, SquashError, WujiTrailerError, WUJI_ZONE_KEY,
};

use super::land_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const RESTORE: &str = "find the op that moved it with ccwuji log --ref refs/heads/integ, then ccwuji restore <op id> \
                       refs/heads/integ --actor <name>";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-9".to_string(),
        key: "land:refs/heads/integ:op-9".to_string(),
        kind: "land".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn report(error: &LandError) -> Report {
    land_error_report("back-out", error, "integ")
}

fn refused(line: &str, owner: &str, next: &str) -> Report {
    Report {
        verb: "back-out".to_string(),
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
        verb: "back-out".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn a_squash_error_is_squashs_report() {
    let error = LandError::Squash(SquashError::RefMissing { refname: "refs/heads/main".to_string() });
    assert_eq!(
        report(&error),
        refused(
            "refs/heads/main does not exist; nothing was written and no ref moved",
            "the repository's branches",
            "create refs/heads/main, then repeat the same command",
        )
    );
}

#[test]
fn a_state_error_is_the_landing_states_report() {
    let path = PathBuf::from("/r/.git/wuji/landing.json");
    let error = LandError::State(LandingStateError::Read { path, source: std::io::Error::other("gone") });
    assert_eq!(report(&error), failed("reading /r/.git/wuji/landing.json failed"));
}

#[test]
fn git_oplog_and_trailers_are_failures_in_the_clis_words() {
    let git = LandError::Git(GitError {
        args: vec!["update-ref".into(), "refs/heads/integ".into(), "abc".into()],
        code: Some(128),
        stderr: "fatal: update text 5521\nsecond line\n".into(),
    });
    assert_eq!(
        report(&git),
        Report {
            lines: vec![
                "git failed while reading or moving integration: git update-ref refs/heads/integ abc: exit code 128: fatal: update text 5521\nsecond line".to_string(),
            ],
            ..failed("")
        }
    );
    let signing = LandError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"));
    let signing = report(&signing);
    assert_eq!(signing.verb, "back-out");
    assert_eq!(
        (signing.outcome.as_str(), signing.next.as_str()),
        (
            "signing-failed",
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
             \u{FDD3}"
        )
    );
    let oplog = LandError::Oplog(OplogError::Malformed { line: None, reason: "oplog text".to_string() });
    assert_eq!(report(&oplog), failed("the op log could not be read or written"));
    let oplog_git = LandError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code: Some(128),
        stderr: "fatal: cannot lock ref 'refs/heads/x'\n".to_string(),
    }));
    let lines = vec![
        "git failed inside the op log: git update-ref --stdin: exit code 128: fatal: cannot lock ref 'refs/heads/x'".to_string(),
    ];
    assert_eq!(report(&oplog_git), Report { lines, ..failed("") });
    let malformed = ChangeIdError::Malformed { text: "x".to_string(), reason: "r".to_string() };
    let trailers = LandError::Trailers(WujiTrailerError::ChangeId(malformed));
    assert_eq!(report(&trailers), failed("the squash commit's Wuji trailers could not be read"));
}

#[test]
fn a_squash_commit_with_no_zone_is_refused_naming_it() {
    assert_eq!(
        report(&LandError::NoZone { commit: oid(A) }),
        refused(
            &format!("squash commit 1111111111111111111111111111111111111111 carries no {WUJI_ZONE_KEY} trailer"),
            "the squash commit",
            "make the squash again: ccwuji squash <zone> --actor <name>",
        )
    );
}

#[test]
fn integration_off_origin_with_no_landing_state_is_refused_with_the_restore_steps() {
    assert_eq!(
        report(&LandError::NoLandingState { origin: oid(A), integration: oid(B) }),
        refused(
            "integration is at 2222222222222222222222222222222222222222, not at origin \
             1111111111111111111111111111111111111111, and no landing state names a landing in flight",
            "refs/heads/integ",
            RESTORE,
        )
    );
}

#[test]
fn integration_elsewhere_is_refused_with_the_restore_steps() {
    assert_eq!(
        report(&LandError::IntegrationElsewhere { expected: oid(A), actual: oid(B) }),
        refused(
            "integration is at 2222222222222222222222222222222222222222, at neither origin nor the landed commit \
             1111111111111111111111111111111111111111",
            "refs/heads/integ",
            RESTORE,
        )
    );
}

#[test]
fn an_integration_branch_with_a_space_is_one_shell_word_in_the_restore_steps() {
    let error = LandError::IntegrationElsewhere { expected: oid(A), actual: oid(B) };
    let answer = land_error_report("back-out", &error, "my integ");
    assert_eq!(answer.owner.as_deref(), Some("refs/heads/my integ"));
    assert_eq!(
        fill_next_words(&answer.next, |word| shell_word_for(word, false)),
        "find the op that moved it with ccwuji log --ref 'refs/heads/my integ', then ccwuji restore <op id> \
         'refs/heads/my integ' --actor <name>"
    );
}

#[test]
fn a_failed_op_is_refused_naming_its_op_id() {
    assert_eq!(
        report(&LandError::OpFailed(record(OpPhase::Failed))),
        refused(
            "op op-9 moved nothing: a ref was not at its expected value",
            "the landing's refs",
            "repeat the same command; it reads the refs afresh",
        )
    );
}

#[test]
fn a_repeated_op_is_refused_naming_its_key() {
    assert_eq!(
        report(&LandError::OpRepeated(record(OpPhase::Done))),
        refused(
            "op key land:refs/heads/integ:op-9 is already done in the op log, so nothing moved",
            "the op log",
            "repeat the same command",
        )
    );
}

#[test]
fn a_protected_ref_is_refused_naming_the_ref_and_its_protector() {
    let protected = |new: &str| LandError::Oplog(OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current: Some(oid(A)),
        new: oid(new),
        by: "the publish guard".to_string(),
    });
    let next = "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat";
    let owner = "whoever publishes this repository";
    assert_eq!(
        report(&protected(B)),
        refused(
            "refs/heads/main is protected by the publish guard: moving it from \
             1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a \
             fast-forward, so nothing moved",
            owner,
            next,
        )
    );
    assert_eq!(
        report(&protected(&"0".repeat(40))),
        refused("refs/heads/main is protected by the publish guard: deleting it is refused", owner, next)
    );
}

#[test]
fn a_held_op_log_lock_is_busy_and_on_land_says_the_landing_state_may_be_written() {
    let error = LandError::Oplog(OplogError::Lock(LockError::Held {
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
    let rows = [
        (
            "land",
            Report {
                verb: "land".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); the landing's merge commit and landing state may \
                             already have been written; refs/heads/integ did not move"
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
            "back-out",
            Report {
                verb: "back-out".to_string(),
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
            },
        ),
    ];
    for (verb, expected) in rows {
        assert_eq!(land_error_report(verb, &error, "integ"), expected, "{verb}");
    }
}
