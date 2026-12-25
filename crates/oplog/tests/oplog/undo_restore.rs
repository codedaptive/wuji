// codechi:test zut
use crate::seeded::{caller, line, movement};
use crate::support::StandIns;
use oplog::{read_op_log_in, restore_in, undo_in};
use wuji_api::GitRefs;
use wuji_types::{ApplyOutcome, Oid, OpPhase, OplogError, ProtectedRef};

const A: &str = "refs/wuji/a";
const B: &str = "refs/wuji/b";
const C: &str = "refs/wuji/evidencex/created";

#[test]
fn undo_reverses_create_update_and_delete_as_one_op_and_repeat_does_not_redo_it() {
    let f = StandIns::new();
    let store = f.memory.store();
    let scope = [A.into()];
    let undo = |protected: &[ProtectedRef]| undo_in(&f.git, store, &scope, &caller("undo-key"), protected);
    assert!(matches!(undo(&[]), Err(OplogError::NothingToUndo { refs }) if refs == scope));
    let old = f.commit(&[], "old");
    let new = f.commit(std::slice::from_ref(&old), "new");
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    f.set_ref(A, &new);
    f.set_ref(C, &new);
    let log = line("target", OpPhase::Done, &[
        movement(A, Some(&old), &new), movement(C, None, &new), movement(B, Some(&old), &zero),
        movement("refs/wuji/noop", Some(&new), &new),
    ]);
    f.memory.set_log_bytes(log.as_bytes());
    assert!(matches!(undo(&[ProtectedRef { refname: A.into(), by: "guard".into() }]),
        Err(OplogError::Protected { refname, .. }) if refname == A));
    assert_eq!(f.memory.log_bytes(), Some(log.into_bytes()));
    let ApplyOutcome::Done(done) = undo(&[]).unwrap() else { panic!("expected undo") };
    assert_eq!(done.moves, [movement(A, Some(&new), &old), movement(C, Some(&new), &zero), movement(B, None, &old)]);
    assert_transaction(&f, "undo", &done);
    assert_eq!(f.git.read_ref(A).unwrap(), Some(old.clone()));
    assert_eq!(f.git.read_ref(B).unwrap(), Some(old));
    assert_eq!(f.git.read_ref(C).unwrap(), None);
    assert!(matches!(undo_in(&f.git, store, &scope, &caller("redo"), &[]), Ok(ApplyOutcome::Done(_))));
    let before = f.memory.log_bytes();
    assert_eq!(undo(&[]).unwrap(), ApplyOutcome::Repeated(done));
    assert_eq!(f.memory.log_bytes(), before);
    assert_eq!(f.git.read_ref(A).unwrap(), Some(new));
}

#[test]
fn undo_refuses_after_a_logged_foreign_move_naming_target_mover_and_actor() {
    let f = StandIns::new();
    let left = f.commit(&[], "left");
    let actual = f.commit(&[], "foreign");
    f.set_ref(A, &left);
    f.set_ref(B, &actual);
    let target = line("target", OpPhase::Done, &[movement(A, None, &left), movement(B, None, &left)]);
    let foreign = line("later", OpPhase::Done, &[movement(B, Some(&left), &actual)]);
    for (suffix, mover) in [("", None), (foreign.as_str(), Some(("later".into(), "by-later".into())))] {
        let log = target.clone() + suffix;
        f.memory.set_log_bytes(log.as_bytes());
        let err = undo_in(&f.git, f.memory.store(), &[A.into()], &caller("undo"), &[]).unwrap_err();
        let OplogError::MovedSince { op_id, refname, left: old, actual: now, moved_by } = err else {
            panic!("expected MovedSince: {err:?}");
        };
        assert_eq!((op_id.as_str(), refname.as_str()), ("target", B));
        assert_eq!((old.as_ref(), now.as_ref()), (Some(&left), Some(&actual)));
        assert_eq!(moved_by, mover);
        assert_eq!(f.memory.log_bytes(), Some(log.into_bytes()));
        assert_eq!(f.git.read_ref(A).unwrap().as_ref(), Some(&left));
    }
}

#[test]
fn restore_updates_creates_and_deletes_to_the_checkpoint_as_one_repeat_safe_op() {
    let f = StandIns::new();
    let old = f.commit(&[], "old");
    let new = f.commit(std::slice::from_ref(&old), "new");
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    f.set_ref(A, &new);
    f.set_ref(B, &new);
    let log = line("checkpoint", OpPhase::Done, &[
        movement(A, None, &old), movement(B, Some(&old), &zero), movement(C, None, &old),
        movement("refs/wuji/unselected", None, &old),
    ]);
    f.memory.set_log_bytes(log.as_bytes());
    let restore = |protected: &[ProtectedRef]| restore_in(&f.git, f.memory.store(), "checkpoint",
        &[A.into(), B.into(), C.into()], &caller("restore-key"), protected);
    assert!(matches!(restore(&[ProtectedRef { refname: A.into(), by: "guard".into() }]),
        Err(OplogError::Protected { refname, .. }) if refname == A));
    assert_eq!(f.memory.log_bytes(), Some(log.into_bytes()));
    let ApplyOutcome::Done(done) = restore(&[]).unwrap() else { panic!("expected restore") };
    assert_eq!(done.moves, [movement(A, Some(&new), &old), movement(B, Some(&new), &zero), movement(C, None, &old)]);
    assert_transaction(&f, "restore", &done);
    assert_eq!(f.git.read_ref(A).unwrap(), Some(old.clone()));
    assert_eq!(f.git.read_ref(B).unwrap(), None);
    assert_eq!(f.git.read_ref(C).unwrap(), Some(old));
    assert_eq!(f.git.read_ref("refs/wuji/unselected").unwrap(), None);
    f.set_ref(A, &new);
    let before = f.memory.log_bytes();
    assert_eq!(restore(&[]).unwrap(), ApplyOutcome::Repeated(done));
    assert_eq!(f.memory.log_bytes(), before);
    assert_eq!(f.git.read_ref(A).unwrap(), Some(new));
}

fn assert_transaction(f: &StandIns, kind: &str, done: &wuji_types::OpRecord) {
    let records = read_op_log_in(f.memory.store()).unwrap().records;
    assert_eq!(records.len(), 3);
    assert_eq!(records[1].phase, OpPhase::Intent);
    assert_eq!(records[1].op_id, done.op_id);
    assert_eq!(records[1].moves, done.moves);
    assert_eq!(&records[2], done);
    assert_eq!(done.phase, OpPhase::Done);
    assert_eq!(done.kind, kind);
    assert_eq!(done.key, format!("{kind}-key"));
    assert_eq!((done.actor.as_str(), done.reason.as_str()), ("agent", "back out"));
}
