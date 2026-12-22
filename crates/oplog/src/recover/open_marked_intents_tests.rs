// codechi:test zut
use crate::{open_marked_intents, MarkedRecord, OpPhase, OpRecord};

#[test]
fn open_intents_come_back_in_log_order_remote_ones_included() {
    use OpPhase::*;
    let marked = |id: &str, phase, remote: Option<&str>| MarkedRecord {
        record: OpRecord {
            op_id: id.into(), key: id.into(), kind: "land".into(), actor: "agent".into(),
            reason: "publish".into(), at: 1, phase, moves: vec![], result: None,
        },
        values: vec![("key".into(), id.into())],
        remote: remote.map(str::to_owned),
    };
    let log = [
        marked("z", Intent, Some("origin")), marked("b", Intent, None),
        marked("c", Intent, Some("other")), marked("a", Intent, None),
        marked("b", Done, None), marked("c", Failed, Some("other")),
    ];
    assert!(open_marked_intents(&[]).is_empty());
    assert_eq!(open_marked_intents(&log), [&log[0], &log[3]]);
}
