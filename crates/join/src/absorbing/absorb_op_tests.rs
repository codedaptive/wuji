// codechi:test rit
//! absorb_op: every field as a literal, from SPEC-join WO-join-10's "The op".

use super::absorb_op;
use gitio::Oid;
use oplog::{Op, RefMove};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn every_field_is_set() {
    let rows = [(
        "one move of the request ref",
        absorb_op(
            "refs/heads/request/r1",
            &oid("1111111111111111111111111111111111111111"),
            &oid("2222222222222222222222222222222222222222"),
            "op-7".to_string(),
            "42@host",
            1763030400,
        ),
        Op {
            op_id: "op-7".to_string(),
            key: "absorb:refs/heads/request/r1:1111111111111111111111111111111111111111:\
                  2222222222222222222222222222222222222222"
                .to_string(),
            kind: "absorb".to_string(),
            actor: "42@host".to_string(),
            reason: "absorb moves refs/heads/request/r1 from 1111111111111111111111111111111111111111 to \
                     2222222222222222222222222222222222222222"
                .to_string(),
            at: 1763030400,
            moves: vec![RefMove {
                refname: "refs/heads/request/r1".to_string(),
                old: Some(oid("1111111111111111111111111111111111111111")),
                new: oid("2222222222222222222222222222222222222222"),
            }],
        },
    )];
    for (name, op, expected) in rows {
        assert_eq!(op, expected, "{name}");
    }
}
