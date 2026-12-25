use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_api::GitRefs;
use wuji_types::{
    LockError, LockName, OpPhase, OpResult, OplogError, RecoverStopped, RefMove, RefUpdate,
    RemoteIntentOutcome,
};

#[test]
fn recover_mixed() {
    let third_failed = ("op-2", "refs/heads/third", OpPhase::Failed, OpResult::NotMoved {
        refs: vec![("refs/heads/third".into(), None)],
    });
    let fourth_done = ("op-3", "refs/heads/fourth", OpPhase::Done, OpResult::Moved);
    for (row, beside) in [
        ("alone", vec![]),
        ("beside_failed", vec![third_failed.clone()]),
        ("beside_failed_and_done", vec![third_failed, fourth_done]),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        let mut op = test_op(&git);
        let topic = op.moves[0].clone();
        let other = RefMove { refname: "refs/heads/other".into(), ..topic.clone() };
        op.moves.push(other.clone());
        log.set_open_intent(&op, &[]);
        git.update_refs(&[RefUpdate {
            refname: "refs/heads/topic".into(), old: None, new: topic.new.clone(),
        }]).unwrap();
        for (op_id, refname, phase, _) in &beside {
            let mut closing = test_op(&git);
            closing.op_id = op_id.to_string();
            closing.key = refname.to_string();
            closing.moves[0].refname = refname.to_string();
            log.set_open_intent(&closing, &[]);
            if *phase == OpPhase::Done {
                git.update_refs(&[RefUpdate {
                    refname: refname.to_string(), old: None, new: topic.new.clone(),
                }]).unwrap();
            }
        }
        for first_pass in [true, false] {
            let Err(RecoverStopped { closed, error: OplogError::Mixed { op_id, key, refs } }) =
                log.recover() else { panic!("{row}") };
            let records = log.read_op_log().unwrap().records;
            let appended = &records[1 + beside.len()..];
            assert_eq!(appended.len(), beside.len(), "{row}");
            for (record, (op_id, _, phase, result)) in appended.iter().zip(&beside) {
                assert_eq!(record.op_id, *op_id, "{row}");
                assert_eq!(record.phase, *phase, "{row}");
                assert_eq!(record.result.as_ref(), Some(result), "{row}");
                assert_eq!(log.open_intent(op_id).unwrap(), None, "{row}");
            }
            if first_pass {
                assert_eq!(closed, appended, "{row}");
            } else {
                assert!(closed.is_empty(), "{row}");
            }
            assert_eq!(op_id, "op-1", "{row}");
            assert_eq!(key, "topic", "{row}");
            assert_eq!(refs, [(topic.clone(), Some(topic.new.clone())), (other.clone(), None)], "{row}");
            assert_eq!(log.open_intent("op-1").unwrap(), Some(op.moves.clone()), "{row}");
        }
    }
}

#[test]
fn recover_release_fault() {
    let git = test_git();
    let log = LogMemory::new(&git);
    let op = test_op(&git);
    log.set_open_intent(&op, &[]);
    git.update_refs(&[RefUpdate {
        refname: "refs/heads/topic".into(), old: None, new: op.moves[0].new.clone(),
    }]).unwrap();
    log.fail_release_once(LockName::Oplog, LockError::BadRecord("release".into()));
    let Err(RecoverStopped { closed, error: OplogError::Lock(LockError::BadRecord(reason)) }) =
        log.recover() else { panic!("expected the release fault") };
    assert_eq!(reason, "release");
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].op_id, "op-1");
    assert_eq!(closed[0].phase, OpPhase::Done);
    assert_eq!(closed[0].result, Some(OpResult::Moved));
    assert_eq!(log.open_intent("op-1").unwrap(), None);
}

#[test]
fn recover_leaves_remote_intent() {
    for (row, moved, beside_unmarked, expected) in [
        ("not moved alone", false, false, None),
        ("moved alone", true, false, None),
        ("not moved beside unmarked", false, true, Some((OpPhase::Failed,
            OpResult::NotMoved { refs: vec![("refs/heads/topic".into(), None)] }))),
        ("moved beside unmarked", true, true, Some((OpPhase::Done, OpResult::Moved))),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        let op = test_op(&git);
        let mut remote = test_op(&git);
        remote.op_id = "op-2".into();
        remote.key = "remote".into();
        remote.moves[0].refname = "refs/heads/remote".into();
        assert!(matches!(log.open_remote_intent(&remote, "origin"),
            Ok(RemoteIntentOutcome::Opened(_))), "{row}");
        if beside_unmarked {
            log.set_open_intent(&op, &[]);
        }
        if moved {
            git.update_refs(&[RefUpdate {
                refname: "refs/heads/remote".into(), old: None, new: remote.moves[0].new.clone(),
            }]).unwrap_or_else(|error| panic!("{row}: {error:?}"));
            if beside_unmarked {
                git.update_refs(&[RefUpdate {
                    refname: "refs/heads/topic".into(), old: None, new: op.moves[0].new.clone(),
                }]).unwrap_or_else(|error| panic!("{row}: {error:?}"));
            }
        }
        let closed = log.recover().unwrap_or_else(|error| panic!("{row}: {error:?}"));
        match expected {
            None => assert!(closed.is_empty(), "{row}"),
            Some((phase, result)) => {
                assert_eq!(closed.len(), 1, "{row}");
                assert_eq!(closed[0].op_id, "op-1", "{row}");
                assert_eq!(closed[0].phase, phase, "{row}");
                assert_eq!(closed[0].result, Some(result), "{row}");
                assert_eq!(log.open_intent("op-1").unwrap(), None, "{row}");
            }
        }
        assert_eq!(log.open_intent("op-2").unwrap(), Some(remote.moves.clone()), "{row}");
        let marked = log.read_marked_log().unwrap();
        let last_remote = marked.records.iter().rev()
            .find(|entry| entry.record.op_id == "op-2")
            .unwrap_or_else(|| panic!("{row}: missing remote record"));
        assert_eq!(last_remote.record.phase, OpPhase::Intent, "{row}");
        assert_eq!(last_remote.remote.as_deref(), Some("origin"), "{row}");
    }
}

#[test]
fn recover() {
    for (moved, phase, result) in [
        (true, OpPhase::Done, OpResult::Moved),
        (false, OpPhase::Failed, OpResult::NotMoved { refs: vec![("refs/heads/topic".into(), None)] }),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        let op = test_op(&git);
        log.set_open_intent(&op, &[("a".into(), "b".into())]);
        if moved {
            git.update_refs(&[RefUpdate {
                refname: "refs/heads/topic".into(), old: None, new: op.moves[0].new.clone(),
            }]).unwrap();
        }
        let closed = log.recover().unwrap();
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].phase, phase);
        assert_eq!(closed[0].result, Some(result));
        assert_eq!(log.open_intent("op-1").unwrap(), None);
        assert_eq!(log.read_valued_log().unwrap().records[1].values, [("a".into(), "b".into())]);
        assert!(log.recover().unwrap().is_empty());
    }
}
