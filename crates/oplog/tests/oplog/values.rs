// codechi:test zut
use crate::{apply::{movement, NAME}, seeded::caller, support::StandIns};
use oplog::{apply_with_values_in, read_valued_log_in, undo_in};
use wuji_types::{ApplyOutcome, OpPhase};

pub fn pairs() -> Vec<(String, String)> {
    [
        ("folder_tree", "4b825dc642cb6eb9a060e54bf8d69288fbee4904"),
        ("note", "say \"hi\"\\back\nline two"),
        ("folder_tree", ""),
    ]
    .map(|(name, value)| (name.to_string(), value.to_string()))
    .to_vec()
}

#[test]
fn undo_keeps_the_ops_values_on_its_done_record() {
    let f = StandIns::new();
    let store = f.memory.store();
    let root = f.commit(&[], "root");
    let op = movement(NAME, None, &root);
    let ApplyOutcome::Done(done) = apply_with_values_in(&f.git, store, &op, &pairs()).unwrap().outcome
        else { panic!("expected applied op") };
    let ApplyOutcome::Done(undo) = undo_in(&f.git, store, &[NAME.into()], &caller("undo"), &[]).unwrap()
        else { panic!("expected undo") };
    let records = read_valued_log_in(store).unwrap().records;
    let original = records.iter().find(|r| r.record == done).unwrap();
    assert_eq!(original.record.phase, OpPhase::Done);
    assert_eq!(original.values, pairs());
    let undone = records.iter().find(|r| r.record == undo).unwrap();
    assert_eq!(undone.record.phase, OpPhase::Done);
    assert!(undone.values.is_empty());
}

#[test]
fn apply_with_values_writes_intent_and_done_carrying_the_values() {
    for stale in [false, true] {
        let f = StandIns::new();
        let store = f.memory.store();
        let root = f.commit(&[], "root");
        if stale { f.set_ref(NAME, &root); }
        let op = movement(NAME, None, &root);
        let got = apply_with_values_in(&f.git, store, &op, &pairs()).unwrap();
        assert_eq!(got.values, pairs());
        let records = read_valued_log_in(store).unwrap().records;
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].record.phase, OpPhase::Intent);
        assert_eq!(records[0].values, pairs());
        assert_eq!(records[1].values, pairs());
        let close = records[1].record.clone();
        if stale {
            assert_eq!(close.phase, OpPhase::Failed);
            assert_eq!(got.outcome, ApplyOutcome::Failed(close));
            continue;
        }
        assert_eq!(close.phase, OpPhase::Done);
        assert_eq!(got.outcome, ApplyOutcome::Done(close.clone()));
        let before = f.memory.log_bytes();
        let again = apply_with_values_in(&f.git, store, &op, &[]).unwrap();
        assert_eq!(again.outcome, ApplyOutcome::Repeated(close));
        assert_eq!(again.values, pairs());
        assert_eq!(f.memory.log_bytes(), before);
    }
}
