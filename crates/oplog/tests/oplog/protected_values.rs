// codechi:test zut
use crate::{apply::{movement, NAME}, protection::{policy, refused_moves}, support::StandIns, values::pairs};
use oplog::{apply_protected_with_values_in, read_valued_log_in};
use wuji_types::{ApplyOutcome, OplogError};
use wuji_api::GitRefs;

#[test]
fn protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes() {
    let f = StandIns::new();
    let apply = |op: &wuji_types::Op| apply_protected_with_values_in(&f.git, f.memory.store(), op, &policy(), &pairs());
    let bad = movement("heads/x", None, &f.commit(&[], "bad"));
    assert!(matches!(apply(&bad), Err(OplogError::BadMove { .. })));
    for op in refused_moves(&f) {
        assert!(matches!(apply(&op), Err(OplogError::Protected { refname, .. }) if refname == NAME));
        assert_eq!(f.git.read_ref(NAME).unwrap(), op.moves[0].old);
        assert_eq!(f.memory.log_bytes(), None);
    }
}

#[test]
fn protected_values_fast_forward_moves_ref_and_records_values() {
    let f = StandIns::new();
    let store = f.memory.store();
    let root = f.commit(&[], "root");
    let tip = f.commit(std::slice::from_ref(&root), "tip");
    f.set_ref(NAME, &root);
    let op = movement(NAME, Some(&root), &tip);
    let got = apply_protected_with_values_in(&f.git, store, &op, &policy(), &pairs()).unwrap();
    let ApplyOutcome::Done(done) = got.outcome else { panic!() };
    assert_eq!(got.values, pairs());
    let rows = read_valued_log_in(store).unwrap().records;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].values, pairs());
    assert_eq!(rows[1].values, pairs());
    let before = f.memory.log_bytes();
    let rewind = movement(NAME, Some(&tip), &root);
    let again = apply_protected_with_values_in(&f.git, store, &rewind, &policy(), &[]).unwrap();
    assert_eq!(again.outcome, ApplyOutcome::Repeated(done));
    assert_eq!(again.values, pairs());
    assert_eq!(f.memory.log_bytes(), before);
    assert_eq!(f.git.read_ref(NAME).unwrap(), Some(tip));
}
