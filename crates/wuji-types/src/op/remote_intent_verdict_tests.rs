// codechi:test zut
use crate::{remote_intent_verdict, MarkedRecord, OpPhase, OpRecord, OpResult, RemoteIntentOutcome};

fn marked(id: &str, key: &str, phase: OpPhase, remote: Option<&str>) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: key.into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![],
            result: if phase == OpPhase::Done { Some(OpResult::Moved) } else { None },
        },
        values: vec![("token".into(), id.into())],
        remote: remote.map(str::to_owned),
    }
}

#[test]
fn remote_intent_verdict_cases() {
    use OpPhase::*;
    let open = marked("open", "target", Intent, Some("origin"));
    let later = marked("later", "target", Intent, Some("backup"));
    let done = marked("done", "target", Done, Some("origin"));
    for (name, records, expected) in [
        ("no matching key", vec![marked("other", "other", Done, Some("origin"))], None),
        ("open remote", vec![open.clone()], Some(RemoteIntentOutcome::AlreadyOpen(open.clone()))),
        ("last open remote", vec![open.clone(), later.clone()], Some(RemoteIntentOutcome::AlreadyOpen(later))),
        ("done", vec![done.clone()], Some(RemoteIntentOutcome::Repeated(done.clone()))),
        ("done wins", vec![done.clone(), open], Some(RemoteIntentOutcome::Repeated(done))),
        ("unmarked intent", vec![marked("local", "target", Intent, None)], None),
        ("failed", vec![marked("failed", "target", Failed, Some("origin"))], None),
    ] {
        assert_eq!(remote_intent_verdict(&records, "target"), expected, "{name}");
    }
}
