//! release_op: every field as a literal.

use crate::release_op::release_op;
use gitio::Oid;
use oplog::{Op, RefMove};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn every_field_is_set() {
    let op = release_op(
        "refs/heads/req/z/r1",
        &oid("1111111111111111111111111111111111111111"),
        &oid("2222222222222222222222222222222222222222"),
        &oid("3333333333333333333333333333333333333333"),
        "op-9".to_string(),
        "42@host",
        1763030400,
    );
    assert_eq!(
        op,
        Op {
            op_id: "op-9".to_string(),
            key: "join-rebase:refs/heads/req/z/r1:1111111111111111111111111111111111111111:\
                  3333333333333333333333333333333333333333:op-9"
                .to_string(),
            kind: "join-rebase".to_string(),
            actor: "42@host".to_string(),
            reason: "release takes refs/heads/req/z/r1 off its partners: from \
                     1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222, \
                     replayed onto 3333333333333333333333333333333333333333"
                .to_string(),
            at: 1763030400,
            moves: vec![RefMove {
                refname: "refs/heads/req/z/r1".to_string(),
                old: Some(oid("1111111111111111111111111111111111111111")),
                new: oid("2222222222222222222222222222222222222222"),
            }],
        }
    );
}
