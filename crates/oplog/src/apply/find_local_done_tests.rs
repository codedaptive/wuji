// codechi:test zut
use super::find_local_done;
use wuji_types::{MarkedRecord, OpPhase, OpRecord};

fn marked(op_id: &str, key: &str, phase: OpPhase, remote: Option<&str>) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: op_id.into(), key: key.into(), kind: "land".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![],
        remote: remote.map(str::to_owned),
    }
}

#[test]
fn finds_the_first_local_done_with_the_key() {
    use OpPhase::*;
    let remote = || marked("remote", "k", Done, Some("origin"));
    let local = || marked("local", "k", Done, None);
    let cases = [
        ("empty log", vec![], None),
        ("remote done", vec![remote()], None),
        ("remote done before local done", vec![remote(), local()], Some("local")),
        ("intent", vec![marked("intent", "k", Intent, None)], None),
        ("failed", vec![marked("failed", "k", Failed, None)], None),
        ("other key", vec![marked("other", "k-longer", Done, None)], None),
        ("two local dones", vec![local(), marked("later", "k", Done, None)], Some("local")),
    ];
    for (name, records, expected) in cases {
        assert_eq!(find_local_done(&records, "k").map(|m| m.record.op_id.as_str()), expected, "{name}");
    }
}
