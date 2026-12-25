// codechi:test zut
use crate::seeded::{line, movement, record};
use crate::support::StandIns;
use oplog::read_marked_log_in;
use wuji_types::{encode_marked_record, open_marked_intents, IntentClose, OpPhase::*, OpResult, OplogError, RecoverStopped};

const A: &str = "refs/wuji/a";
const B: &str = "refs/wuji/b";

#[test]
fn recover_in() {
    let f = StandIns::new();
    let store = f.memory.store();
    assert!(oplog::recover_in(&f.git, store).unwrap().is_empty());
    assert_eq!(f.memory.log_bytes(), None);
    let new = f.commit(&[], "new");
    f.set_ref(A, &new);
    let moved = [movement(A, None, &new)];
    let missing = [movement(B, None, &new), movement(A, Some(&new), &new)];
    let remote = record("push", "publish", Intent, &moved);
    let log = line("z", Intent, &moved) + "{\n" + &encode_marked_record(&remote, &[], Some("origin"))
        + "\n" + &line("a", Intent, &missing);
    let malformed = format!("{log}{{}}\n");
    f.memory.set_log_bytes(malformed.as_bytes());
    let Err(RecoverStopped { closed, error: OplogError::Malformed { line: Some(5), .. } }) = oplog::recover_in(&f.git, store)
    else { panic!("expected malformed line 5") };
    assert!(closed.is_empty());
    assert_eq!(f.memory.log_bytes(), Some(malformed.into_bytes()));
    f.memory.set_log_bytes(log.as_bytes());
    let closed = oplog::recover_in(&f.git, store).unwrap();
    assert_eq!(closed.len(), 2);
    assert_eq!((closed[0].op_id.as_str(), closed[0].phase), ("z", Done));
    assert_eq!(closed[0].result, Some(OpResult::Moved));
    assert_eq!((closed[1].op_id.as_str(), closed[1].phase), ("a", Failed));
    assert_eq!(closed[1].result, Some(OpResult::NotMoved { refs: vec![(B.into(), None), (A.into(), Some(new))] }));
    assert!(oplog::recover_in(&f.git, store).unwrap().is_empty());
    let log = read_marked_log_in(store).unwrap();
    assert_eq!(log.records.len(), 5);
    assert_eq!(log.torn_lines, [2]);
    assert_eq!(open_marked_intents(&log.records), [&log.records[1]]);
    assert_eq!(log.records[1].record, remote);
}

#[test]
fn a_true_mix_of_changing_moves_is_refused_with_every_actual_value() {
    let f = StandIns::new();
    let new = f.commit(&[], "new");
    f.set_ref(A, &new);
    let moves = [movement(A, None, &new), movement(B, None, &new)];
    let log = line("first", Intent, &moves) + &line("moved", Intent, &moves[..1])
        + &line("second", Intent, &moves) + &line("absent", Intent, &moves[1..]);
    f.memory.set_log_bytes(log.as_bytes());
    let store = f.memory.store();
    let Err(RecoverStopped { closed, error: OplogError::Mixed { op_id, refs, .. } }) = oplog::recover_in(&f.git, store)
    else { panic!("expected mixed") };
    assert_eq!(closed.len(), 2);
    assert_eq!((closed[0].op_id.as_str(), closed[0].phase), ("moved", Done));
    assert_eq!((closed[1].op_id.as_str(), closed[1].phase), ("absent", Failed));
    assert_eq!(op_id, "first");
    assert_eq!(refs, [(moves[0].clone(), Some(new)), (moves[1].clone(), None)]);
    let records = read_marked_log_in(store).unwrap().records;
    assert_eq!(records.len(), 6);
    assert_eq!(closed[0], records[4].record);
    assert_eq!(closed[1], records[5].record);
    assert_eq!(open_marked_intents(&records), [&records[0], &records[2]]);
}

#[test]
fn close_intent_in() {
    let f = StandIns::new();
    let store = f.memory.store();
    let new = f.commit(&[], "push");
    let refs = vec![(A.into(), Some(new.clone())), (B.into(), None)];
    let moves = [movement(A, None, &new), movement(B, None, &new), movement("refs/backup", None, &new)];
    let intent = record("push", "publish", Intent, &moves);
    let values = vec![("token".into(), "abc".into())];
    let log = encode_marked_record(&intent, &values, Some("origin")) + "\n";
    for (close, phase, result) in [
        (IntentClose::Done, Done, OpResult::Moved),
        (IntentClose::Failed { refs: refs.clone() }, Failed, OpResult::NotMoved { refs }),
    ] {
        f.memory.set_log_bytes(log.as_bytes());
        let closed = oplog::close_intent_in(store, "push", close).unwrap();
        assert_eq!(closed.record.phase, phase);
        assert_eq!(closed.record.result, Some(result));
        assert_eq!(closed.record.moves, moves);
        assert_eq!(closed.values, values);
        assert_eq!(closed.remote.as_deref(), Some("origin"));
        let records = read_marked_log_in(store).unwrap().records;
        assert_eq!(records.len(), 2);
        assert_eq!(records[1], closed);
        let before = f.memory.log_bytes();
        for id in ["push", "missing"] {
            assert!(matches!(oplog::close_intent_in(store, id, IntentClose::Done), Err(OplogError::NotOpen { op_id }) if op_id == id));
            assert_eq!(f.memory.log_bytes(), before);
        }
    }
}
