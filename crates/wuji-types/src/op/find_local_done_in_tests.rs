// codechi:test zut
use crate::{find_local_done_in, MarkedRecord, OpPhase, OpRecord};

fn marked(id: &str, key: &str, phase: OpPhase, remote: Option<&str>) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: key.into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![("token".into(), id.into())], remote: remote.map(str::to_owned),
    }
}

#[test]
fn find_local_done_in_cases() {
    use OpPhase::*;
    for (name, records, expected) in [
        ("empty log", vec![], None),
        ("remote done only", vec![marked("remote", "target", Done, Some("origin"))], None),
        (
            "remote done before local done",
            vec![marked("remote", "target", Done, Some("origin")), marked("local", "target", Done, None)],
            Some(marked("local", "target", Done, None)),
        ),
        (
            "first local done wins",
            vec![marked("first", "target", Done, None), marked("later", "target", Done, None)],
            Some(marked("first", "target", Done, None)),
        ),
        ("local intent is skipped", vec![marked("intent", "target", Intent, None)], None),
        ("local failure is skipped", vec![marked("failed", "target", Failed, None)], None),
        ("another key", vec![marked("other", "other", Done, None)], None),
        ("longer key with matching prefix", vec![marked("other", "target-longer", Done, None)], None),
    ] {
        assert_eq!(find_local_done_in(&records, "target").cloned(), expected, "{name}");
    }
}
