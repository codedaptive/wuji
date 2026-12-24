// codechi:test zut
use super::checkpoint_op;
use wuji_types::{Oid, PushLease, PushRef};
use wuji_types::{Op, RefMove};

#[test]
fn records_the_branch_and_the_kept_ref_in_push_order() {
    let tip = Oid::parse(&"a".repeat(40)).unwrap();
    let r = Oid::parse(&"b".repeat(40)).unwrap();
    let pushes = [
        PushRef { refname: "branch".into(), new: Some(tip.clone()), lease: PushLease::At(r.clone()) },
        PushRef { refname: "kept".into(), new: Some(r.clone()), lease: PushLease::Absent },
    ];
    assert_eq!(checkpoint_op("branch", "op1".into(), "actor", 12, &pushes).unwrap(), Op {
        key: "save-push:branch:op1".into(), op_id: "op1".into(), kind: "save-push".into(),
        actor: "actor".into(), reason: "save-push puts branch on the remote".into(), at: 12,
        moves: vec![
            RefMove { refname: "branch".into(), old: Some(r.clone()), new: tip },
            RefMove { refname: "kept".into(), old: None, new: r },
        ],
    });
}
