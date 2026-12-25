// codechi:test zut
use super::checkpoint_intent_closes;
use wuji_types::Oid;
use wuji_types::{IntentClose, MarkedRecord, OpPhase, OpRecord, OpResult, RefMove};

#[test]
fn settles_only_open_matching_pushes_of_the_kind_in_log_order() {
    let id = Oid::parse(&"a".repeat(40)).unwrap();
    let records: Vec<_> = [
        ("first", "save-push", Some("peer"), vec!["kept", "branch"], OpPhase::Intent),
        ("other", "save-push", Some("peer"), vec!["other"], OpPhase::Intent),
        ("push", "push", Some("peer"), vec!["branch"], OpPhase::Intent),
        ("backup", "land-backup", Some("peer"), vec!["branch"], OpPhase::Intent),
        ("local", "save-push", None, vec!["branch"], OpPhase::Intent),
        ("remote", "save-push", Some("else"), vec!["branch"], OpPhase::Intent),
        ("closed", "save-push", Some("peer"), vec!["branch"], OpPhase::Intent),
        ("closed", "save-push", Some("peer"), vec!["branch"], OpPhase::Done),
        ("last", "save-push", Some("peer"), vec!["branch"], OpPhase::Intent),
    ].into_iter().map(|(op, kind, remote, names, phase)| MarkedRecord {
        remote: remote.map(str::to_owned), values: vec![],
        record: OpRecord {
            op_id: op.into(), key: op.into(), kind: kind.into(), actor: "me".into(), at: 1, reason: "r".into(),
            moves: names.into_iter().map(|name| RefMove { refname: name.into(), old: None, new: id.clone() }).collect(),
            result: (phase == OpPhase::Done).then_some(OpResult::Moved), phase,
        },
    }).collect();
    let listed = [(id, "branch".into())];
    for (kind, expected) in [
        ("save-push", vec![
            ("first".to_string(), IntentClose::Failed { refs: vec![("kept".into(), None)] }),
            ("last".into(), IntentClose::Done),
        ]),
        ("push", vec![("push".into(), IntentClose::Done)]),
    ] {
        assert_eq!(checkpoint_intent_closes(&records, kind, "peer", "branch", &listed), expected, "{kind}");
    }
}
