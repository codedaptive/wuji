use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_api::GitRefs;
use wuji_types::{OpPhase, OpResult, RefUpdate};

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
