// codechi:test zut
use crate::{find_local_done_moving_in, MarkedRecord, Oid, OpPhase, OpRecord, RefMove};

fn marked(id: &str, phase: OpPhase, remote: Option<&str>, refs: Vec<&str>) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: "target".into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase,
            moves: refs.into_iter().map(|refname| RefMove {
                refname: refname.into(), old: None, new: Oid::parse(&"a".repeat(40)).unwrap(),
            }).collect(),
            result: None,
        },
        values: vec![("token".into(), id.into())], remote: remote.map(str::to_owned),
    }
}

#[test]
fn find_local_done_moving_in_cases() {
    use OpPhase::*;
    for (name, records, expected) in [
        ("empty log", vec![], None),
        ("remote only", vec![marked("remote", Done, Some("origin"), vec!["refs/heads/zone"])], None),
        (
            "newest local wins",
            vec![marked("first", Done, None, vec!["refs/heads/zone"]), marked("later", Done, None, vec!["refs/heads/zone"])],
            Some(marked("later", Done, None, vec!["refs/heads/zone"])),
        ),
        ("other ref", vec![marked("other", Done, None, vec!["refs/heads/other"])], None),
        ("longer refname with matching prefix", vec![marked("longer", Done, None, vec!["refs/heads/zone-longer"])], None),
        ("local intent", vec![marked("intent", Intent, None, vec!["refs/heads/zone"])], None),
        ("local failed", vec![marked("failed", Failed, None, vec!["refs/heads/zone"])], None),
    ] {
        assert_eq!(find_local_done_moving_in(&records, "refs/heads/zone").cloned(), expected, "{name}");
    }
}
