// codechi:test zut
use crate::{apply::test_op, support::StandIns};
use oplog::{encode_marked_record, intent_record, open_remote_intent_in};
use wuji_types::{MarkedRecord, OpPhase, OpResult, RemoteIntentOutcome};

#[test]
fn done_wins_over_an_open_marked_intent_with_the_key() {
    let op = test_op("new", "me", vec![]);
    let mut a = MarkedRecord { record: intent_record(&op), remote: Some("origin".into()), values: vec![] };
    a.record.op_id = "a".into();
    let mut b = a.clone();
    b.record.op_id = "b".into();
    b.remote = Some("second".into());
    let mut done = a.clone();
    done.record.phase = OpPhase::Done;
    done.record.result = Some(OpResult::Moved);
    let mut failed = a.clone();
    failed.record.phase = OpPhase::Failed;
    failed.record.result = Some(OpResult::NotMoved { refs: vec![] });
    let mut other = done.clone();
    other.record.key = "different".into();
    let local = MarkedRecord { remote: None, ..a.clone() };
    let opened = RemoteIntentOutcome::Opened(MarkedRecord { record: intent_record(&op), ..a.clone() });
    for (seed, expected) in [
        (vec![&done, &b], RemoteIntentOutcome::Repeated(done.clone())),
        (vec![&a, &b], RemoteIntentOutcome::AlreadyOpen(b.clone())),
        (vec![&a, &failed], opened.clone()), (vec![&other], opened.clone()), (vec![&local], opened),
    ] {
        let f = StandIns::new();
        let text: String = seed.iter().map(|m| encode_marked_record(&m.record, &[], m.remote.as_deref()) + "\n").collect();
        f.memory.set_log_bytes(text.as_bytes());
        let got = open_remote_intent_in(&f.git, f.memory.store(), &op, "origin").unwrap();
        assert_eq!(got, expected, "{text}");
        if !matches!(got, RemoteIntentOutcome::Opened(_)) {
            assert_eq!(f.memory.log_bytes().unwrap(), text.as_bytes());
        }
    }
}
