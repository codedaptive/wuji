// codechi:test rit
//! squash_part_refs_joined, as literal text: the first two moves' refnames joined, fewer when the op moved fewer.

use super::squash_part_refs_joined;
use gitio::Oid;
use oplog::{OpPhase, OpRecord, OpResult, RefMove};

fn record(refnames: &[&str]) -> OpRecord {
    let a = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-part:k".to_string(),
        kind: "land-squash-part".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase: OpPhase::Failed,
        moves: refnames
            .iter()
            .map(|refname| RefMove { refname: refname.to_string(), old: None, new: a.clone() })
            .collect(),
        result: Some(OpResult::Moved),
    }
}

#[test]
fn joins_the_first_two_refnames() {
    let two = ["refs/wuji/squash/land", "refs/heads/zone/land"];
    let three = ["refs/wuji/squash/land", "refs/heads/zone/land", "refs/wuji/replayed/land/x"];
    let rows: [(&[&str], &str, &str); 5] = [
        (&two, " or ", "refs/wuji/squash/land or refs/heads/zone/land"),
        (&two, " nor ", "refs/wuji/squash/land nor refs/heads/zone/land"),
        (&three, " or ", "refs/wuji/squash/land or refs/heads/zone/land"),
        (&["refs/wuji/squash/land"], " or ", "refs/wuji/squash/land"),
        (&[], " or ", ""),
    ];
    for (refnames, joiner, expected) in rows {
        assert_eq!(squash_part_refs_joined(&record(refnames), joiner), expected, "{refnames:?} {joiner:?}");
    }
}
