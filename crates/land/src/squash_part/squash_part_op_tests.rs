// codechi:test zut
use super::squash_part_op;
use wuji_types::Oid;
use wuji_types::RefMove;

fn oid(hex: &str) -> Oid { Oid::parse(hex).unwrap() }

#[test]
fn squash_part_op_records_the_key_and_ordered_moves() {
    let squash = RefMove { refname: "refs/wuji/squash/land".into(), old: None, new: oid("1111111111111111111111111111111111111111") };
    let zone = RefMove { refname: "refs/heads/zone/land".into(), old: Some(oid("2222222222222222222222222222222222222222")), new: oid("3333333333333333333333333333333333333333") };
    let record = RefMove { refname: "refs/wuji/replayed/land/old".into(), old: None, new: oid("4444444444444444444444444444444444444444") };
    let rows = [
        (squash.clone(), zone.clone(), "land-squash-part:refs/wuji/squash/land:none:1111111111111111111111111111111111111111:2222222222222222222222222222222222222222:3333333333333333333333333333333333333333:op-1"),
        (RefMove { old: Some(oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")), ..squash }, RefMove { old: None, ..zone }, "land-squash-part:refs/wuji/squash/land:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:1111111111111111111111111111111111111111:none:3333333333333333333333333333333333333333:op-1"),
    ];
    for (squash, zone, key) in rows {
        let op = squash_part_op(&squash, &zone, vec![record.clone()], "op-1".into(), "actor", 42);
        assert_eq!(op.kind, "land-squash-part");
        assert_eq!(op.key, key);
        assert_eq!(op.moves, vec![squash.clone(), zone.clone(), record.clone()]);
        assert_eq!((op.op_id.as_str(), op.actor.as_str(), op.at), ("op-1", "actor", 42));
        assert!(op.reason.contains(&squash.refname));
        assert!(op.reason.contains(&zone.refname));
    }
}
