use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_api::GitRefs;
use wuji_types::{
    OpPhase, OpResult, OplogError, RecoverStopped, RefMove, RefUpdate, RemoteIntentOutcome,
};

#[test]
fn recover_mixed() {
    for (row, beside_failed) in [("alone", false), ("beside_failed", true)] {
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
        if beside_failed {
            let mut failed = test_op(&git);
            failed.op_id = "op-2".into();
            failed.key = "third".into();
            failed.moves[0].refname = "refs/heads/third".into();
            log.set_open_intent(&failed, &[]);
        }
        for first_pass in [true, false] {
            let Err(RecoverStopped { closed, error: OplogError::Mixed { op_id, key, refs } }) =
                log.recover() else { panic!("{row}") };
            if beside_failed && first_pass {
                assert_eq!(closed.len(), 1, "{row}");
                assert_eq!(closed[0].op_id, "op-2", "{row}");
                assert_eq!(closed[0].phase, OpPhase::Failed, "{row}");
                assert_eq!(closed[0].result, Some(OpResult::NotMoved {
                    refs: vec![("refs/heads/third".into(), None)],
                }), "{row}");
            } else {
                assert!(closed.is_empty(), "{row}");
            }
            assert_eq!(op_id, "op-1", "{row}");
            assert_eq!(key, "topic", "{row}");
            assert_eq!(refs, [(topic.clone(), Some(topic.new.clone())), (other.clone(), None)], "{row}");
            assert_eq!(log.open_intent("op-1").unwrap(), Some(op.moves.clone()), "{row}");
            if beside_failed {
                assert_eq!(log.open_intent("op-2").unwrap(), None);
                let records = log.read_op_log().unwrap().records;
                assert_eq!(records.len(), 3);
                assert_eq!(records[2].op_id, "op-2");
                assert_eq!(records[2].phase, OpPhase::Failed);
                assert_eq!(records[2].result, Some(OpResult::NotMoved {
                    refs: vec![("refs/heads/third".into(), None)],
                }));
            }
        }
    }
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
