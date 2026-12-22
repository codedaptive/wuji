use gitio::Oid;
use oplog::RefMove;

use super::force_op;

#[test]
fn force_op_without_a_branch_moves_only_snapshot_refs() {
    let snap = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let name = "refs/wuji/trysnap/red/one/2";
    let kept = "refs/wuji/dropped/red/one/op/snapshot".to_string();
    let create = RefMove { refname: kept.clone(), old: None, new: snap.clone() };
    let delete = RefMove {
        refname: name.to_string(),
        old: Some(snap.clone()),
        new: Oid::parse("0000000000000000000000000000000000000000").unwrap(),
    };
    for (id, source, kept, expected) in [
        ("empty", None, vec![], vec![]),
        ("saved", Some((name, &snap)), vec![], vec![delete.clone()]),
        ("op", Some((name, &snap)), vec![(kept, snap.clone())], vec![create, delete]),
    ] {
        let op = force_op(id.to_string(), "harness", 7, "refs/heads/try/red/one/2", source, &kept).unwrap();
        assert_eq!(op.moves, expected, "{id}");
        assert_eq!(op.kind, "folder-drop");
        assert_eq!(op.actor, "harness");
        assert_eq!(op.at, 7);
        assert_eq!(op.op_id, id);
        assert!(op.key.ends_with(id));
    }
}
