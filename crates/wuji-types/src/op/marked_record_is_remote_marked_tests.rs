// codechi:test zut
use crate::{MarkedRecord, OpPhase, OpRecord};

#[test]
fn is_remote_marked_only_with_a_remote() {
    for (remote, expected) in [(Some("origin"), true), (Some(""), true), (None, false)] {
        let marked = MarkedRecord {
            record: OpRecord {
                op_id: "a".into(), key: "a".into(), kind: "land".into(), actor: "agent".into(),
                reason: "publish".into(), at: 1, phase: OpPhase::Intent, moves: vec![], result: None,
            },
            values: vec![],
            remote: remote.map(str::to_owned),
        };
        assert_eq!(marked.is_remote_marked(), expected, "{remote:?}");
    }
}
