// codechi:test zut
use super::{history_matches, HistoryFilter::{Actor, Key, Ref}};
use crate::{OpPhase, OpRecord, RefMove};
use wuji_types::Oid;

#[test]
fn ref_matches_the_second_of_two_moves() {
    let mut record = OpRecord {
        op_id: "op-1".into(), key: "land:a".into(), kind: "land".into(), actor: "agent-a".into(),
        reason: "land".into(), at: 1, phase: OpPhase::Intent, result: None,
        moves: ["refs/heads/main", "refs/heads/landing"].into_iter().map(|name| RefMove {
            refname: name.into(), old: None, new: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
        }).collect(),
    };
    for (filter, expected) in [
        (Ref("refs/heads/landing".into()), true), (Ref("refs/heads/land".into()), false),
        (Key("land:a".into()), true), (Key("LAND:A".into()), false),
        (Key("land:".into()), false), (Key("land:b".into()), false),
        (Actor("agent-a".into()), true), (Actor("agent".into()), false),
    ] {
        assert_eq!(history_matches(&record, &filter), expected, "{filter:?}");
    }
    record.moves.clear();
    assert!(!history_matches(&record, &Ref("refs/heads/landing".into())));
}
