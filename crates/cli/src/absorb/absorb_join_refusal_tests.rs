// codechi:test rit

use std::path::PathBuf;

use wuji_types::{JoinError, JoinRunError, LockError, LockRecord, Oid, OpPhase, OpRecord, OplogError};

use super::absorb_join_refusal;
use verbs::report::{ExitCode, Holder, OutValue, Report};

const SAVE: &str = "ccwuji save \"<sentence>\"";
const MOVED: &str = "the snapshot ref moved as the work was saved first";

type Expected = (ExitCode, &'static str, Option<&'static str>, &'static str);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn op_failed() -> JoinRunError {
    JoinRunError::OpFailed(OpRecord {
        op_id: "op-7".to_string(),
        key: "absorb:refs/heads/req/core/fix-1:k".to_string(),
        kind: "absorb".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase: OpPhase::Failed,
        moves: Vec::new(),
        result: None,
    })
}

#[test]
fn absorb_join_refusal_answers() {
    const ONE: &str = "1111111111111111111111111111111111111111";
    const COORDINATOR: Expected =
        (ExitCode::Refused, "refused", Some("the zone coordinator"), "ask the zone coordinator");
    const REQUEST: Expected = (ExitCode::Refused, "refused", Some("this request"), SAVE);
    const FAILED: Expected = (ExitCode::Failure, "failed", None, "repeat the same command");
    let protected = OplogError::Protected {
        refname: "refs/heads/zone/core".to_string(),
        current: Some(oid(ONE)),
        new: oid("2222222222222222222222222222222222222222"),
        by: "join".to_string(),
    };
    let unrelated = JoinRunError::Unrelated {
        zone_ref: "refs/heads/zone/core".to_string(),
        request_ref: "refs/heads/req/core/fix-1".to_string(),
    };
    let zone_line = "zone ref refs/heads/zone/core does not exist, so absorb rewrites nothing; nothing moved";
    let id = || oid(ONE);
    let rows = vec![
        ("zone missing", Holder::Request, JoinRunError::ZoneMissing("refs/heads/zone/core".into()), None, Some(COORDINATOR), Some(zone_line), None, None),
        ("protected", Holder::Request, JoinRunError::Oplog(protected), None, Some(COORDINATOR), Some("refs/heads/zone/core is protected by join, so absorb rewrites nothing; nothing moved"), None, None),
        ("request missing", Holder::Request, JoinRunError::RequestMissing("refs/heads/req/core/fix-1".into()), None, Some(REQUEST), Some("request ref refs/heads/req/core/fix-1 does not exist, so absorb rewrites nothing; nothing moved"), None, None),
        ("merge commit", Holder::Request, JoinRunError::Replay(JoinError::MergeCommit(id())), None, Some(REQUEST), Some("commit 111111111111 of this request has more than one parent, so absorb rewrites nothing; nothing moved"), None, None),
        ("root commit", Holder::Request, JoinRunError::Replay(JoinError::RootCommit(id())), None, Some(REQUEST), Some("commit 111111111111 of this request has no parent, so absorb rewrites nothing; nothing moved"), None, None),
        ("empty author date", Holder::Request, JoinRunError::Replay(JoinError::EmptyAuthorDate(id())), None, Some(REQUEST), Some("commit 111111111111 of this request has an empty author date, so absorb rewrites nothing; nothing moved"), None, None),
        ("op failed", Holder::Request, op_failed(), None, Some(FAILED), None, None, None),
        ("unrelated", Holder::Request, unrelated, None, Some(FAILED), None, None, None),
        ("parent", Holder::Checkout, JoinRunError::ZoneMissing("refs/heads/topic".into()), None, None, Some("topic does not exist"), None, None),
        ("parent moved", Holder::Checkout, JoinRunError::ZoneMissing("refs/heads/topic".into()), Some(MOVED), None, Some("topic does not exist"), None, None),
        ("branch", Holder::Checkout, JoinRunError::RequestMissing("refs/heads/feature/x".into()), None, None, Some("the branch feature/x does not exist, so absorb rewrites nothing; nothing moved"), Some("this checkout"), Some("make the checkout again with ccwuji folder new")),
        ("branch moved", Holder::Checkout, JoinRunError::RequestMissing("refs/heads/feature/x".into()), Some(MOVED), None, Some("the branch feature/x does not exist, so absorb rewrites nothing; nothing moved"), Some("this checkout"), Some("make the checkout again with ccwuji folder new")),
        ("merge", Holder::Checkout, JoinRunError::Replay(JoinError::MergeCommit(id())), None, None, Some("commit 111111111111 of this checkout has more than one parent, so absorb rewrites nothing; nothing moved"), Some("this checkout"), None),
        ("root", Holder::Checkout, JoinRunError::Replay(JoinError::RootCommit(id())), None, None, Some("commit 111111111111 of this checkout has no parent, so absorb rewrites nothing; nothing moved"), Some("this checkout"), None),
        ("date", Holder::Checkout, JoinRunError::Replay(JoinError::EmptyAuthorDate(id())), None, None, Some("commit 111111111111 of this checkout has an empty author date, so absorb rewrites nothing; nothing moved"), Some("this checkout"), None),
        ("checkout protected", Holder::Checkout, JoinRunError::Oplog(OplogError::Protected { refname: "refs/heads/feature/x".into(), current: Some(id()), new: id(), by: "join".into() }), None, None, Some("feature/x is protected by join, so absorb rewrites nothing; nothing moved"), Some("whoever moved feature/x"), Some("read what moved it with ccwuji log --ref refs/heads/feature/x, then ccwuji absorb")),
    ];
    let mut failed = Vec::new();
    for (name, holder, error, moved, expected, line, owner, next) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let report = absorb_join_refusal(&error, moved, holder, None);
            if let Some((exit, outcome, owner, next)) = expected {
                assert_eq!(report.verb, "absorb", "{name}");
                assert_eq!(report.exit, exit, "{name}");
                assert_eq!(report.outcome, outcome, "{name}");
                assert_eq!(report.owner.as_deref(), owner, "{name}");
                assert_eq!(report.next, next, "{name}");
                assert_eq!(report.lines.len(), 1, "{name}");
            } else {
                assert_eq!(report.exit, ExitCode::Refused, "{name}");
                assert_eq!(report.outcome, "refused", "{name}");
                if let Some(owner) = owner { assert_eq!(report.owner.as_deref(), Some(owner), "{name}"); }
                if let Some(next) = next { assert_eq!(report.next, next, "{name}"); }
                for text in report.lines.iter().map(String::as_str).chain(report.owner.as_deref()) {
                    assert!(!text.contains("zone") && !text.contains("request"), "{name}: {text}");
                }
            }
            if let Some(line) = line {
                let lines: Vec<&str> = moved.into_iter().chain(std::iter::once(line)).collect();
                assert_eq!(report.lines, lines, "{name}");
            }
        }));
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
    let refused = absorb_join_refusal(&JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()), Some(MOVED), Holder::Request, None);
    assert_eq!(refused.lines, vec![MOVED, zone_line], "moved first, refused");
    let failed = absorb_join_refusal(&op_failed(), Some(MOVED), Holder::Request, None);
    assert_eq!(failed.lines.len(), 2, "moved first, failed");
    assert_eq!(failed.lines[0], MOVED, "moved first, failed");
    let signing = wuji_types::GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let unsigned = absorb_join_refusal(&JoinRunError::Git(signing), Some(MOVED), Holder::Request, None);
    assert_eq!(unsigned.verb, "absorb", "moved first, signing");
    assert_eq!(unsigned.outcome, "signing-failed", "moved first, signing");
    assert_eq!(unsigned.lines[0], MOVED, "moved first, signing");
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder_after_the_preceding_move() {
    let lock = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    });
    let display = lock.to_string();
    let report = absorb_join_refusal(&JoinRunError::Oplog(lock), Some(MOVED), Holder::Request, None);
    assert_eq!(
        report,
        Report {
            verb: "absorb".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                MOVED.to_string(),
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
    assert!(!format!("{report:?}").contains(&display));
}
