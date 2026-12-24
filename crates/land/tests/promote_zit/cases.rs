// codechi:test zit
use crate::fixture::{protected, refs, Fixture, ACTOR, CANDIDATE};
use land::{promote, PromoteError, Promoted};
use oplog_memory::LogMemory;
use wuji_api::{GitRemote, LogOps};
use wuji_types::{Op, OpPhase, OpResult, PushLease, PushOutcome, PushRef, RefMove, RemoteIntentOutcome};

#[test]
fn promote_cases() {
    for case in ["create", "forward", "held ancestor", "held tip", "not forward", "diverged", "push only", "repeat after kill", "unprotected", "missing commit"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        if matches!(case, "forward" | "held ancestor" | "held tip" | "not forward" | "push only") {
            let first = if case == "forward" { &fx.c1 } else { &fx.c2 };
            promote(&fx.git, &log, &refs(), &protected(), "candidate", first.as_str(), ACTOR).unwrap();
        }
        if case == "diverged" {
            promote(&fx.git, &log, &refs(), &protected(), "candidate", fx.base.as_str(), ACTOR).unwrap();
            fx.set_remote(&fx.side);
        }
        if case == "push only" {
            fx.set_remote(&fx.c1);
        }
        if case == "repeat after kill" {
            let op_id = log.new_op_id();
            let op = Op {
                key: format!("promote-push:origin:{CANDIDATE}:{}:{}:{op_id}", fx.c1, fx.c2),
                op_id, kind: "promote-push".into(), actor: ACTOR.into(),
                reason: "interrupted promote".into(), at: log.unix_now(),
                moves: vec![RefMove { refname: CANDIDATE.into(), old: Some(fx.c1.clone()), new: fx.c2.clone() }],
            };
            assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
            let push = PushRef { refname: CANDIDATE.into(), new: Some(fx.c2.clone()), lease: PushLease::Absent };
            assert_eq!(fx.git.push_labelled("origin", &[push], None, false).unwrap(), vec![PushOutcome::Pushed]);
        }
        let before = log.read_marked_log().unwrap().records.len();
        let (branch, commit) = match case {
            "held ancestor" => ("candidate", fx.c1.as_str()),
            "not forward" => ("candidate", fx.side.as_str()),
            "unprotected" => ("other", fx.c1.as_str()),
            "missing commit" => ("candidate", "refs/heads/no-such-commit-wuji"),
            "create" => ("candidate", fx.c1.as_str()),
            _ => ("candidate", fx.c2.as_str()),
        };
        let result = promote(&fx.git, &log, &refs(), &protected(), branch, commit, ACTOR);
        match case {
            "create" => {
                assert_eq!(result.unwrap(), Promoted::Moved { from: None, to: fx.c1.clone(), pushed: true }, "{case}");
                let records = log.read_marked_log().unwrap().records;
                let steps: Vec<_> = records.iter().map(|r| (r.record.kind.as_str(), r.record.phase, r.remote.as_deref())).collect();
                assert_eq!(steps, vec![("promote-push", OpPhase::Intent, Some("origin")), ("promote-push", OpPhase::Done, Some("origin")), ("promote", OpPhase::Intent, None), ("promote", OpPhase::Done, None)]);
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c1.clone()), Some(fx.c1.clone())));
            }
            "forward" => {
                assert_eq!(result.unwrap(), Promoted::Moved { from: Some(fx.c1.clone()), to: fx.c2.clone(), pushed: true });
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2.clone())));
            }
            "held ancestor" | "held tip" => {
                let to = if case == "held ancestor" { &fx.c1 } else { &fx.c2 };
                assert_eq!(result.unwrap(), Promoted::Held { to: to.clone() }, "{case}");
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2.clone())));
                assert_eq!(log.read_marked_log().unwrap().records.len(), before);
            }
            "not forward" => {
                assert!(matches!(result, Err(PromoteError::NotForward { found, to }) if found == fx.c2 && to == fx.side));
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2.clone())));
                assert_eq!(log.read_marked_log().unwrap().records.len(), before);
            }
            "diverged" => {
                assert!(matches!(result, Err(PromoteError::RemoteDiverged { found, to }) if found == fx.side && to == fx.c2));
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.base.clone()), Some(fx.side.clone())));
                assert_eq!(log.read_marked_log().unwrap().records.len(), before);
            }
            "push only" => {
                assert_eq!(result.unwrap(), Promoted::Pushed { from: Some(fx.c1.clone()), to: fx.c2.clone() });
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2.clone())));
            }
            "repeat after kill" => {
                assert_eq!(result.unwrap(), Promoted::Moved { from: None, to: fx.c2.clone(), pushed: false });
                assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2.clone())));
                let records = log.read_marked_log().unwrap().records;
                let pushes: Vec<_> = records.iter().filter(|r| r.record.kind == "promote-push").collect();
                assert_eq!(pushes.len(), 2);
                assert_eq!(pushes[0].record.phase, OpPhase::Intent);
                assert_eq!(pushes[1].record.phase, OpPhase::Done);
                assert_eq!(pushes[1].record.op_id, pushes[0].record.op_id);
                assert_eq!(pushes[1].record.result, Some(OpResult::Moved));
                assert_eq!(pushes[1].remote.as_deref(), Some("origin"));
            }
            "unprotected" | "missing commit" => {
                if case == "unprotected" {
                    assert!(matches!(result, Err(PromoteError::NotProtected { branch }) if branch == "other"));
                } else {
                    assert!(matches!(result, Err(PromoteError::NoCommit { commit }) if commit == "refs/heads/no-such-commit-wuji"));
                }
                assert_eq!((fx.local(), fx.remote_tip()), (None, None));
                assert_eq!(log.read_marked_log().unwrap().records.len(), before);
            }
            _ => unreachable!(),
        }
    }
}
