// codechi:test zit
use crate::apply::test_op;
use crate::seeded::{caller, line, movement};
use crate::support::StandIns;
use oplog::{apply_in, close_intent_in, open_remote_intent_in, read_marked_log_in, restore_in,
    undo_in};
use wuji_api::GitRefs;
use wuji_types::{ApplyOutcome, IntentClose, Oid, OpPhase, OplogError, RemoteIntentOutcome};

const A: &str = "refs/wuji/a";
const B: &str = "refs/wuji/b";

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
