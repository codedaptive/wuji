// codechi:test zut
use crate::{open_intents_in, MarkedRecord, OpPhase, OpRecord};

fn marked(id: &str, phase: OpPhase) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: id.into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![("token".into(), id.into())], remote: Some("origin".into()),
    }
}

#[test]
fn open_intents_in_cases() {
    use OpPhase::*;
    let first = marked("z", Intent);
    let last = marked("a", Intent);
    for (name, records, expected) in [
        ("open", vec![first.clone()], vec![first.clone()]),
        ("closed done", vec![marked("b", Intent), marked("b", Done)], vec![]),
        ("closed failed", vec![marked("c", Intent), marked("c", Failed)], vec![]),
        ("log order", vec![first.clone(), marked("b", Intent), last.clone(), marked("b", Done)], vec![first.clone(), last.clone()]),
    ] {
        let actual: Vec<MarkedRecord> = open_intents_in(&records, |m| &m.record).into_iter().cloned().collect();
        assert_eq!(actual, expected, "{name}");
    }
}
