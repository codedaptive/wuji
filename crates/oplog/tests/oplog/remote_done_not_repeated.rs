// codechi:test zit
use crate::{apply::test_op, seeded::movement, support::StandIns};
use oplog::{apply_in, apply_protected_in, apply_protected_with_step_in, apply_protected_with_values_in, apply_with_values_in, close_intent_in, open_remote_intent_in};
use wuji_api::GitRefs;
use wuji_types::{ApplyOutcome, IntentClose, RemoteIntentOutcome};

#[test]
fn remote_done_not_repeated() {
    let mut failures = Vec::new();
    for row in ["apply_in", "apply_with_values_in", "apply_protected_in", "apply_protected_with_values_in", "apply_protected_with_step_in"] {
        let result = std::panic::catch_unwind(|| {
            let f = StandIns::new();
            let store = f.memory.store();
            let old = f.commit(&[], "old");
            let new = f.commit(std::slice::from_ref(&old), "new");
            let remote_ref = "refs/heads/remote";
            let local_ref = "refs/heads/local";
            f.set_ref(remote_ref, &old);
            f.set_ref(local_ref, &old);
            let remote = test_op("remote", "agent", vec![movement(remote_ref, Some(&old), &new)]);
            let RemoteIntentOutcome::Opened(intent) = open_remote_intent_in(&f.git, store, &remote, "origin").unwrap()
                else { panic!("{row}: expected remote intent") };
            close_intent_in(store, &intent.record.op_id, IntentClose::Done).unwrap();
            let mut local = test_op("local", "agent", vec![movement(local_ref, Some(&old), &new)]);
            local.key = remote.key.clone();
            let apply = || match row {
                "apply_in" => apply_in(&f.git, store, &local).unwrap(),
                "apply_with_values_in" => apply_with_values_in(&f.git, store, &local, &[]).unwrap().outcome,
                "apply_protected_in" => apply_protected_in(&f.git, store, &local, &[]).unwrap(),
                "apply_protected_with_values_in" => apply_protected_with_values_in(&f.git, store, &local, &[], &[]).unwrap().outcome,
                "apply_protected_with_step_in" => apply_protected_with_step_in(&f.git, store, &local, &[], &[], || Ok(())).unwrap().outcome,
                _ => unreachable!(),
            };
            let first = apply();
            let ApplyOutcome::Done(done) = first else { panic!("{row}: expected Done, got {first:?}") };
            assert_eq!(f.git.read_ref(local_ref).unwrap(), Some(new), "{row}");
            assert_eq!(apply(), ApplyOutcome::Repeated(done), "{row}");
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
