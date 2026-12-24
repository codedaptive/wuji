// codechi:test zut
use super::promote_op;
use wuji_types::{Oid, Op, RefMove};

#[test]
fn promote_op_cases() {
    let a = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let b = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let rows = [
        (None, None, Op {
            key: "promote:refs/heads/candidate:absent:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:op-1".into(),
            op_id: "op-1".into(), kind: "promote".into(), actor: "alice".into(),
            reason: "promote moves refs/heads/candidate from absent to bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
            at: 42, moves: vec![RefMove { refname: "refs/heads/candidate".into(), old: None, new: b.clone() }],
        }),
        (Some("origin"), Some(&a), Op {
            key: "promote-push:origin:refs/heads/candidate:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:op-1".into(),
            op_id: "op-1".into(), kind: "promote-push".into(), actor: "alice".into(),
            reason: "promote-push moves refs/heads/candidate from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa to bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
            at: 42, moves: vec![RefMove { refname: "refs/heads/candidate".into(), old: Some(a.clone()), new: b.clone() }],
        }),
    ];
    for (remote, old, expected) in rows {
        assert_eq!(promote_op(remote, "refs/heads/candidate", old, &b, "op-1".into(), "alice", 42), expected);
    }
}
