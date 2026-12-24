// codechi:test rit
//! absorb_join_refusal: each arm's exit, outcome, owner, next and line as SPEC-cli 02 ("ccwuji absorb") gives them,
//! a held op log lock busy naming its holder, and `moved` first in every report. The errors are built as data; a
//! failure's line comes from join's pure Display impls, so its rows check only that there is one.

use std::path::PathBuf;

use gitio::Oid;
use oplog::{LockError, LockRecord, OpPhase, OpRecord, OplogError};
use wuji_types::{JoinError, JoinRunError};

use super::absorb_join_refusal;
use crate::report::{ExitCode, OutValue, Report};

const SAVE: &str = "ccwuji save \"<sentence>\"";
const MOVED: &str = "the snapshot ref moved as the work was saved first";

/// The expected exit, outcome, owner and next.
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
    let rows: Vec<(&str, JoinRunError, Expected, Option<&str>)> = vec![
        ("zone missing", JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()), COORDINATOR, Some(zone_line)),
        ("protected", JoinRunError::Oplog(protected), COORDINATOR,
            Some("refs/heads/zone/core is protected by join, so absorb rewrites nothing; nothing moved")),
        ("request missing", JoinRunError::RequestMissing("refs/heads/req/core/fix-1".to_string()), REQUEST,
            Some("request ref refs/heads/req/core/fix-1 does not exist, so absorb rewrites nothing; nothing moved")),
        ("merge commit", JoinRunError::Replay(JoinError::MergeCommit(oid(ONE))), REQUEST, Some(concat!(
            "commit 111111111111 of this request has more than one parent, ",
            "so absorb rewrites nothing; nothing moved",
        ))),
        ("root commit", JoinRunError::Replay(JoinError::RootCommit(oid(ONE))), REQUEST,
            Some("commit 111111111111 of this request has no parent, so absorb rewrites nothing; nothing moved")),
        ("empty author date", JoinRunError::Replay(JoinError::EmptyAuthorDate(oid(ONE))), REQUEST, Some(concat!(
            "commit 111111111111 of this request has an empty author date, ",
            "so absorb rewrites nothing; nothing moved",
        ))),
        ("op failed", op_failed(), FAILED, None),
        ("unrelated", unrelated, FAILED, None),
    ];
    for (name, error, (exit, outcome, owner, next), line) in rows {
        let report = absorb_join_refusal(&error, None);
        assert_eq!(report.verb, "absorb", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.owner.as_deref(), owner, "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(report.lines.len(), 1, "{name}");
        if let Some(line) = line {
            assert_eq!(report.lines[0], line, "{name}");
        }
    }
    let refused = absorb_join_refusal(&JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()), Some(MOVED));
    assert_eq!(refused.lines, vec![MOVED, zone_line], "moved first, refused");
    let failed = absorb_join_refusal(&op_failed(), Some(MOVED));
    assert_eq!(failed.lines.len(), 2, "moved first, failed");
    assert_eq!(failed.lines[0], MOVED, "moved first, failed");
    let signing = gitio::GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let unsigned = absorb_join_refusal(&JoinRunError::Git(signing), Some(MOVED));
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
    let report = absorb_join_refusal(&JoinRunError::Oplog(lock), Some(MOVED));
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
