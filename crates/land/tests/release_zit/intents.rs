use crate::fixture::{commit, error, fixture, pinned, set, CANDIDATE, DEVELOP, POLICY};
use crate::scripted::Scripted;
use crate::step::Step;
use land::{add_release, ReleaseOutcome};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{OpPhase, OpResult, RefMove};

#[test]
fn add_release_remote_intent_rows() {
    let mut failures = Vec::new();
    for name in ["successful pushes", "failed push read back unchanged", "failed push landed",
        "failed push read back changed", "stale push", "hook refused push", "dry run", "no policy"] {
        let result = std::panic::catch_unwind(|| {
            let f = fixture((name != "no policy").then_some(POLICY));
            let log = LogMemory::new(&f.local);
            let mut request = pinned(&f.base, &f.base, &f.policy);
            if name == "successful pushes" || name == "stale push" {
                set(&f.origin, DEVELOP, &f.base);
            }
            let ahead = (name == "failed push read back changed" || name == "stale push" || name == "hook refused push")
                .then(|| commit(&f.origin, None, &[f.base.clone()], "ahead"));
            if name == "failed push read back unchanged" {
                f.local.fail_once("push_labelled", error());
            }
            if name == "dry run" {
                request.dry_run = true;
            }
            let step = match name {
                "failed push landed" => Some(Step::ErrorAfter),
                "failed push read back changed" => Some(Step::MoveThenError(ahead.clone().unwrap())),
                "stale push" => Some(Step::MoveBefore(ahead.clone().unwrap())),
                "hook refused push" => Some(Step::MoveThenHook(ahead.clone().unwrap())),
                _ => None,
            };
            let answer = match step {
                Some(step) => add_release(&Scripted::new(&f.local, &f.origin, step), &log, &f.refs, &request),
                None => add_release(&f.local, &log, &f.refs, &request),
            }.unwrap();
            let marked = log.read_marked_log().unwrap();
            let remote: Vec<_> = marked.records.iter().filter(|r| r.remote.is_some()).collect();
            match name {
                "successful pushes" => {
                    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
                    assert_eq!(remote.len(), 4);
                    for (offset, name) in [(0, "origin"), (2, "backup")] {
                        let intent = remote[offset];
                        let done = remote[offset + 1];
                        assert_eq!(intent.remote.as_deref(), Some(name));
                        assert_eq!(intent.record.phase, OpPhase::Intent);
                        assert_eq!(intent.record.op_id, answer.op_id);
                        assert_eq!(intent.record.kind, "add-release");
                        assert_eq!(intent.record.moves, vec![
                            RefMove { refname: DEVELOP.into(), old: (name == "origin").then(|| f.base.clone()), new: f.base.clone() },
                            RefMove { refname: CANDIDATE.into(), old: None, new: f.base.clone() },
                        ]);
                        assert_eq!(done.remote.as_deref(), Some(name));
                        assert_eq!(done.record.phase, OpPhase::Done);
                        assert_eq!(done.record.op_id, answer.op_id);
                        assert_eq!(done.record.key, intent.record.key);
                    }
                }
                "failed push read back unchanged" => {
                    assert_eq!(answer.outcome, ReleaseOutcome::PushFailed { remote: "origin".into(), git_line: "first stderr line".into() });
                    assert_eq!(remote.len(), 2);
                    let intent = remote[0];
                    let failed = remote[1];
                    assert_eq!(intent.remote.as_deref(), Some("origin"));
                    assert_eq!(intent.record.phase, OpPhase::Intent);
                    assert_eq!(intent.record.op_id, answer.op_id);
                    assert_eq!(failed.remote.as_deref(), Some("origin"));
                    assert_eq!(failed.record.op_id, answer.op_id);
                    assert_eq!(failed.record.key, intent.record.key);
                    assert_eq!(failed.record.phase, OpPhase::Failed);
                    assert_eq!(failed.record.result, Some(OpResult::NotMoved { refs: vec![
                        (DEVELOP.into(), None), (CANDIDATE.into(), None),
                    ] }));
                }
                "failed push landed" | "failed push read back changed" | "stale push" => {
                    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
                    assert!(remote.len() >= 2);
                    let intent = remote[0];
                    let close = remote[1];
                    assert_eq!(intent.remote.as_deref(), Some("origin"));
                    assert_eq!(intent.record.phase, OpPhase::Intent);
                    assert_eq!(intent.record.op_id, answer.op_id);
                    assert_eq!(intent.record.moves, vec![
                        RefMove { refname: DEVELOP.into(), old: (name == "stale push").then(|| f.base.clone()), new: f.base.clone() },
                        RefMove { refname: CANDIDATE.into(), old: None, new: f.base.clone() },
                    ]);
                    assert_eq!(close.remote.as_deref(), Some("origin"));
                    assert_eq!(close.record.op_id, answer.op_id);
                    assert_eq!(close.record.key, intent.record.key);
                    if name == "failed push landed" {
                        assert_eq!(close.record.phase, OpPhase::Done);
                        assert_eq!(close.record.result, Some(OpResult::Moved));
                    } else {
                        assert_eq!(close.record.phase, OpPhase::Failed);
                        assert_eq!(close.record.result, Some(OpResult::NotMoved { refs: vec![
                            (DEVELOP.into(), if name == "stale push" { Some(f.base.clone()) } else { ahead.clone() }),
                            (CANDIDATE.into(), None),
                        ] }));
                    }
                }
                "hook refused push" => {
                    assert_eq!(answer.outcome, ReleaseOutcome::PushRefused {
                        remote: "origin".into(), refname: DEVELOP.into(), reason: "declined by a hook".into(),
                    });
                    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), ahead);
                    assert_eq!(remote.len(), 2);
                    let intent = remote[0];
                    let failed = remote[1];
                    assert_eq!(intent.remote.as_deref(), Some("origin"));
                    assert_eq!(intent.record.phase, OpPhase::Intent);
                    assert_eq!(intent.record.op_id, answer.op_id);
                    assert_eq!(intent.record.moves, vec![
                        RefMove { refname: DEVELOP.into(), old: None, new: f.base.clone() },
                        RefMove { refname: CANDIDATE.into(), old: None, new: f.base.clone() },
                    ]);
                    assert_eq!(failed.remote.as_deref(), Some("origin"));
                    assert_eq!(failed.record.op_id, answer.op_id);
                    assert_eq!(failed.record.key, intent.record.key);
                    assert_eq!(failed.record.phase, OpPhase::Failed);
                    assert_eq!(failed.record.result, Some(OpResult::NotMoved { refs: vec![
                        (DEVELOP.into(), None), (CANDIDATE.into(), None),
                    ] }));
                }
                "dry run" => {
                    assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
                    assert!(remote.is_empty());
                }
                "no policy" => {
                    assert!(matches!(answer.outcome, ReleaseOutcome::Policy(_)));
                    assert!(remote.is_empty());
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() {
            eprintln!("FAIL: {name}");
            failures.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
