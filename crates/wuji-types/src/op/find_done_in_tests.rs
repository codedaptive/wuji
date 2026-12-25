// codechi:test zut
use crate::{find_done_in, MarkedRecord, OpPhase, OpRecord};

fn marked(id: &str, key: &str, phase: OpPhase) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: key.into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![("token".into(), id.into())], remote: Some("origin".into()),
    }
}

#[test]
fn find_done_in_cases() {
    use OpPhase::*;
    let done = marked("done", "target", Done);
    for (name, records, expected) in [
        ("done for key", vec![done.clone()], Some(done.clone())),
        ("intent only", vec![marked("intent", "target", Intent)], None),
        ("another key", vec![marked("other", "other", Done)], None),
        ("no records", vec![], None),
        ("failed only", vec![marked("failed", "target", Failed)], None),
        ("longer key", vec![marked("longer", "target-longer", Done)], None),
        (
            "done after unmatched",
            vec![
                marked("intent", "target", Intent),
                marked("failed", "target", Failed),
                marked("longer", "target-longer", Done),
                done.clone(),
            ],
            Some(done.clone()),
        ),
        ("first done", vec![done.clone(), marked("later", "target", Done)], Some(done)),
    ] {
        assert_eq!(find_done_in(&records, "target", |m| &m.record).cloned(), expected, "{name}");
    }
}
