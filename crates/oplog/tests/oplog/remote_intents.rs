// codechi:test zut
use crate::{apply::{movement, NAME}, support::StandIns};
use oplog::{open_remote_intent_in, read_marked_log_in};
use wuji_types::{OpPhase, OplogError, RemoteIntentOutcome};
use wuji_api::GitRefs;

#[test]
fn open_remote_intent_writes_one_marked_intent_and_moves_no_ref() {
    let f = StandIns::new();
    let op = movement(NAME, None, &f.commit(&[], "tip"));
    let store = f.memory.store();
    let RemoteIntentOutcome::Opened(m) = open_remote_intent_in(&f.git, store, &op, "origin").unwrap() else { panic!() };
    assert_eq!(m.record.phase, OpPhase::Intent);
    assert_eq!(m.record.moves, op.moves);
    assert_eq!(m.remote.as_deref(), Some("origin"));
    assert!(m.values.is_empty());
    assert_eq!(read_marked_log_in(store).unwrap().records, [m]);
    assert_eq!(f.git.read_ref(NAME).unwrap(), None);
    assert!(f.git.labels().is_empty());
}

#[test]
fn bad_ref_name_is_bad_move_and_writes_nothing() {
    let f = StandIns::new();
    for name in ["heads/main", "refs/a..b"] {
        let op = movement(name, None, &f.commit(&[], "tip"));
        let result = open_remote_intent_in(&f.git, f.memory.store(), &op, "origin");
        assert!(matches!(result, Err(OplogError::BadMove { refname, .. }) if refname == name));
        assert_eq!(f.memory.log_bytes(), None);
    }
}
