// codechi:test zut
use crate::{open_unremoted_intents, MarkedRecord, OpPhase, OpRecord};

#[test]
fn open_unremoted_intents_leave_out_remote_marks() {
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
        marked("d", Intent, None), marked("b", Done, None),
        marked("c", Failed, Some("other")),
    ];
    assert!(open_unremoted_intents(&[]).is_empty());
    assert_eq!(open_unremoted_intents(&log), [&log[3], &log[4]]);

    let closed_then_open = [
        marked("e", Intent, None), marked("e", Done, None), marked("f", Intent, None),
    ];
    let open = open_unremoted_intents(&closed_then_open);
    assert_eq!(open, [&closed_then_open[2]]);
    assert_eq!(open[0].values, vec![("key".to_owned(), "f".to_owned())]);
}
