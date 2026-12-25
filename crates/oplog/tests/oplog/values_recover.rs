// codechi:test zut
use crate::{apply::{movement, NAME}, support::StandIns, values::pairs};
use oplog::{append_valued_record_in, apply_with_values_in, intent_record, read_valued_log_in, recover_in};
use wuji_types::{ApplyOutcome, OpPhase};

#[test]
fn recovered_repeat() {
    let f = StandIns::new();
    let store = f.memory.store();
    let root = f.commit(&[], "root");
    let op = movement(NAME, None, &root);
    append_valued_record_in(store, &intent_record(&op), &pairs()).unwrap();
    f.set_ref(NAME, &root);
    let closed = recover_in(&f.git, store).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].phase, OpPhase::Done);
    assert_eq!(read_valued_log_in(store).unwrap().records[1].values, pairs());
    let before = f.memory.log_bytes();
    let repeat = apply_with_values_in(&f.git, store, &op, &[]).unwrap();
    assert_eq!(repeat.outcome, ApplyOutcome::Repeated(closed[0].clone()));
    assert_eq!(repeat.values, pairs());
    assert!(f.git.labels().is_empty());
    assert_eq!(f.memory.log_bytes(), before);
}
