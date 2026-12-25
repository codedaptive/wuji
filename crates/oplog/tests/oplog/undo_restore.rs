// codechi:test zut
use crate::apply::test_op;
use crate::seeded::{caller, line, movement};
use crate::support::StandIns;
use oplog::{apply_in, close_intent_in, open_remote_intent_in, read_marked_log_in, read_op_log_in,
    restore_in, undo_in};
use wuji_api::GitRefs;
use wuji_types::{ApplyOutcome, IntentClose, Oid, OpPhase, OplogError, ProtectedRef, RemoteIntentOutcome};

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

#[test]
fn undo_and_restore_pass_over_a_remote_marked_record_of_the_same_ref() {
    let mut failures = Vec::new();
    for row in ["undo", "restore", "foreign"] {
        let result = std::panic::catch_unwind(|| {
            let f = StandIns::new();
            let store = f.memory.store();
            let name = "refs/heads/req/z/r";
            let local = f.commit(&[], "local");
            let remote = f.commit(&[], "remote");
            let later = f.commit(&[], "later");
            f.set_ref(A, &local);
            f.set_ref(name, &local);
            let mut log = line("local", OpPhase::Done, &[
                movement(A, None, &local), movement(name, None, &local),
            ]);
            if row == "foreign" {
                f.set_ref(name, &later);
                log += &line("foreign", OpPhase::Done, &[movement(name, Some(&local), &later)]);
            }
            f.memory.set_log_bytes(log.as_bytes());
            let push = test_op("push", "pusher", vec![movement(name, Some(&local), &remote)]);
            let RemoteIntentOutcome::Opened(intent) = open_remote_intent_in(&f.git, store, &push, "origin").unwrap()
                else { panic!("{row}: expected remote intent") };
            let closed = close_intent_in(store, &intent.record.op_id, IntentClose::Done).unwrap();
            assert_eq!(closed.remote.as_deref(), Some("origin"), "{row}");
            assert_eq!(f.git.read_ref(name).unwrap(), Some(if row == "foreign" { later.clone() } else { local.clone() }), "{row}");
            match row {
                "undo" => {
                    let ApplyOutcome::Done(done) = undo_in(&f.git, store, &[name.into()], &caller("undo"), &[]).unwrap()
                        else { panic!("{row}: expected undo") };
                    let zero = Oid::parse(&"0".repeat(40)).unwrap();
                    assert_eq!(done.moves, [movement(A, Some(&local), &zero), movement(name, Some(&local), &zero)], "{row}");
                    assert_eq!(f.git.read_ref(name).unwrap(), None, "{row}");
                }
                "restore" => {
                    let checkpoint = test_op("checkpoint", "agent", vec![movement(B, None, &local)]);
                    assert!(matches!(apply_in(&f.git, store, &checkpoint).unwrap(), ApplyOutcome::Done(_)), "{row}");
                    let change = test_op("later", "agent", vec![movement(name, Some(&local), &later)]);
                    assert!(matches!(apply_in(&f.git, store, &change).unwrap(), ApplyOutcome::Done(_)), "{row}");
                    let ApplyOutcome::Done(done) = restore_in(&f.git, store, "local", &[name.into()], &caller("restore-local"), &[]).unwrap()
                        else { panic!("{row}: expected restore") };
                    assert_eq!(done.moves, [movement(name, Some(&later), &local)], "{row}");
                    let change_again = test_op("later-again", "agent", vec![movement(name, Some(&local), &later)]);
                    assert!(matches!(apply_in(&f.git, store, &change_again).unwrap(), ApplyOutcome::Done(_)), "{row}");
                    let ApplyOutcome::Done(done) = restore_in(&f.git, store, "checkpoint", &[name.into()], &caller("restore-checkpoint"), &[]).unwrap()
                        else { panic!("{row}: expected restore") };
                    assert_eq!(done.moves, [movement(name, Some(&later), &local)], "{row}");
                    assert_eq!(f.git.read_ref(name).unwrap(), Some(local.clone()), "{row}");
                }
                "foreign" => {
                    let err = undo_in(&f.git, store, &[A.into()], &caller("undo"), &[]).unwrap_err();
                    let OplogError::MovedSince { op_id, refname, moved_by, .. } = err
                        else { panic!("{row}: expected MovedSince: {err:?}") };
                    assert_eq!((op_id.as_str(), refname.as_str()), ("local", name), "{row}");
                    assert_eq!(moved_by, Some(("foreign".into(), "by-foreign".into())), "{row}");
                    assert_eq!(f.git.read_ref(name).unwrap(), Some(later.clone()), "{row}");
                }
                _ => unreachable!(),
            }
            let records = read_marked_log_in(store).unwrap().records;
            assert!(records.contains(&closed), "{row}: remote close changed");
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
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
