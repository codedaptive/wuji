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
    let moves = [
        RefMove { refname: "branch".into(), old: Some(r.clone()), new: tip },
        RefMove { refname: "kept".into(), old: None, new: r },
    ];
    for (kind, count, key, reason) in [
        ("save-push", 2, "save-push:branch:op1", "save-push puts branch on the remote"),
        ("push", 1, "push:branch:op1", "push puts branch on the remote"),
    ] {
        assert_eq!(checkpoint_op(kind, "branch", "op1".into(), "actor", 12, &pushes[..count]).unwrap(), Op {
            key: key.into(), op_id: "op1".into(), kind: kind.into(),
            actor: "actor".into(), reason: reason.into(), at: 12, moves: moves[..count].to_vec(),
        }, "{kind}");
    }
}
