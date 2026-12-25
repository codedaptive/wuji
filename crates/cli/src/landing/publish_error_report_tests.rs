// codechi:test rit

use std::path::PathBuf;

use wuji_types::{
    GitError, HotfixRefusal, LandError, LandRefs, LandingStateError, LockError, LockRecord, Oid, OpPhase, OplogError,
    PublishError, PushRefusal, SquashError,
};

use super::publish_error_report;
use verbs::report::{ExitCode, OutValue, Report};

fn refs() -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integ".to_string(),
        remote: "upstream".to_string(),
    }
}

fn refused(lines: &[&str], owner: &str, next: &str) -> Report {
    Report {
        verb: "publish".to_string(),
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
        verb: "publish".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

fn push_refused(refusal: HotfixRefusal) -> Report {
    publish_error_report(&PublishError::PushRefused { refname: "refs/heads/main".to_string(), refusal }, &refs())
}

fn push_refused_report(why: &str) -> Report {
    Report {
        verb: "publish".to_string(),
        exit: ExitCode::Refused,
        outcome: "push-refused".to_string(),
        lines: vec![
            format!("the remote upstream refused the push of refs/heads/main: {why}"),
            "the remote's refs/heads/main is still at the landing's starting origin, and the landing is still in flight".to_string(),
        ],
        owner: Some("the remote upstream".to_string()),
        next: "clear what the remote refused, then ccwuji publish --actor <name>".to_string(),
        fields: vec![
            ("refname".to_string(), OutValue::Text("refs/heads/main".to_string())),
            ("refusal".to_string(), OutValue::Text(why.to_string())),
            ("pushed".to_string(), OutValue::Bool(false)),
        ],
    }
}

#[test]
fn a_squash_error_is_squashs_report_as_publish() {
    let error = PublishError::Squash(SquashError::RefMissing { refname: "refs/remotes/upstream/main".to_string() });
    assert_eq!(
        publish_error_report(&error, &refs()),
        refused(
            &["refs/remotes/upstream/main does not exist; nothing was written and no ref moved"],
            "the repository's branches",
            "create refs/remotes/upstream/main, then repeat the same command",
        )
    );
}

#[test]
fn a_land_error_names_the_configured_integration_branch() {
    let a = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let b = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let error = PublishError::Land(LandError::IntegrationElsewhere { expected: a, actual: b });
    assert_eq!(
        publish_error_report(&error, &refs()),
        refused(
            &["integration is at 2222222222222222222222222222222222222222, at neither origin nor the landed commit \
               1111111111111111111111111111111111111111"],
            "refs/heads/integ",
            "find the op that moved it with ccwuji log --ref refs/heads/integ, then ccwuji restore <op id> \
             refs/heads/integ --actor <name>",
        )
    );
}

#[test]
fn a_state_error_is_the_landing_states_report_as_publish() {
    let path = PathBuf::from("/r/.git/wuji/landing.json");
    let error = PublishError::State(LandingStateError::Remove { path, source: std::io::Error::other("busy") });
    assert_eq!(publish_error_report(&error, &refs()), failed("removing /r/.git/wuji/landing.json failed"));
}

#[test]
fn git_and_oplog_failures_name_git_command_details() {
    let git = PublishError::Git(GitError {
        args: vec!["ls-remote".to_string(), "upstream".to_string(), "refs/heads/main".to_string()],
        code: Some(128),
        stderr: "fatal: 'upstream' does not appear to be a git repository\nfatal: Could not read\n".to_string(),
    });
    assert_eq!(
        publish_error_report(&git, &refs()),
        Report {
            verb: "publish".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "git failed while reading or pushing to the remote, or reading a ref".to_string(),
                "git ls-remote upstream refs/heads/main exited 128: fatal: 'upstream' does not appear to be a git repository".to_string(),
            ],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
    let oplog = PublishError::Oplog(OplogError::Malformed { line: None, reason: "oplog text".to_string() });
    assert_eq!(publish_error_report(&oplog, &refs()), failed("the op log could not be written"));
    let oplog_git = PublishError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code: Some(128),
        stderr: "fatal: cannot lock ref 'refs/heads/main'\nmore\n".to_string(),
    }));
    assert_eq!(
        publish_error_report(&oplog_git, &refs()),
        Report {
            verb: "publish".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "git failed inside the op log".to_string(),
                "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/main'".to_string(),
            ],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn push_refusals_report_why_and_the_landing_state() {
    for (refusal, words) in [
        (HotfixRefusal::Push(PushRefusal::StaleLease), "its value was not the one leased"),
        (HotfixRefusal::Push(PushRefusal::NonFastForward), "it is not a fast-forward"),
        (HotfixRefusal::Push(PushRefusal::Hook), "a hook on the remote declined it"),
        (
            HotfixRefusal::Push(PushRefusal::Other("[rejected] (fetch first)".to_string())),
            "git's summary was [rejected] (fetch first)",
        ),
        (
            HotfixRefusal::Guard("the origin's rule lacks publish-proof".to_string()),
            "the origin's rule lacks publish-proof",
        ),
        (HotfixRefusal::Guard("the origin has no evidence rule".to_string()), "the origin has no evidence rule"),
    ] {
        assert_eq!(push_refused(refusal), push_refused_report(words), "{words}");
    }
}

#[test]
fn a_checked_out_branch_is_refused_with_pushed_false_last() {
    let error = PublishError::CheckedOut { branch: "main".to_string(), paths: vec![PathBuf::from("/work/main")] };
    assert_eq!(
        publish_error_report(&error, &refs()),
        Report {
            verb: "publish".to_string(),
            exit: ExitCode::Refused,
            outcome: "checked-out".to_string(),
            lines: vec![
                "main is checked out at /work/main, so moving it would leave that checkout's files behind the branch"
                    .to_string(),
                "nothing was pushed or moved".to_string(),
            ],
            owner: Some("whoever works in /work/main".to_string()),
            next: "git -C /work/main switch --detach, then repeat the same command".to_string(),
            fields: vec![
                ("branch".to_string(), OutValue::Text("main".to_string())),
                ("checked_out".to_string(), OutValue::Texts(vec!["/work/main".to_string()])),
                ("pushed".to_string(), OutValue::Bool(false)),
            ],
        }
    );
}

#[test]
fn a_missing_remote_branch_is_refused_naming_remote_and_branch() {
    let error = PublishError::RemoteMissing { remote: "upstream".to_string(), refname: "refs/heads/main".to_string() };
    assert_eq!(
        publish_error_report(&error, &refs()),
        refused(
            &["upstream has no refs/heads/main to publish onto; nothing was pushed"],
            "the remote upstream",
            "create refs/heads/main on upstream, then ccwuji publish --actor <name>",
        )
    );
}

#[test]
fn a_push_intent_names_its_op_id_and_says_open_or_already_done() {
    let open = refused(
        &["the push intent op-3 for this move is still open: a publish stopped between its steps, so nothing was \
           pushed or changed"],
        "the op log",
        "ccwuji publish --actor <name>: a plain publish reads the remote and closes the intent",
    );
    let done = refused(
        &["the push intent op-3 for this move was already done when publish opened it, so nothing was pushed"],
        "the op log",
        "check upstream's main, then ccwuji publish --actor <name>",
    );
    for (phase, expected) in [(OpPhase::Intent, open), (OpPhase::Done, done)] {
        let error = PublishError::PushIntent { op_id: "op-3".to_string(), phase };
        assert_eq!(publish_error_report(&error, &refs()), expected, "{phase:?}");
    }
}

fn held_op_log_lock() -> OplogError {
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
    })
}

#[test]
fn a_held_op_log_lock_bare_or_inside_a_land_error_is_busy_naming_its_holder() {
    let expected = Report {
        verb: "publish".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec!["the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                     1763100000 (unix seconds); an earlier step of this publish may already have run"
            .to_string()],
        owner: Some("pid 4242 on build-7".to_string()),
        next: "repeat the same command later".to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ],
    };
    let shown = held_op_log_lock().to_string();
    for (case, error) in [
        ("Oplog", PublishError::Oplog(held_op_log_lock())),
        ("Land(Oplog)", PublishError::Land(LandError::Oplog(held_op_log_lock()))),
    ] {
        let report = publish_error_report(&error, &refs());
        assert_eq!(report, expected, "{case}");
        assert!(!format!("{report:?}").contains(&shown), "{case}: {report:?}");
    }
}
