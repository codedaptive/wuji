// codechi:test zut
use super::evidence_fetched_op;
use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

#[test]
fn evidence_fetched_op_creates_one_record() {
    let op = evidence_fetched_op(
        "refs/wuji/evidence/tip/ci".into(),
        Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        &ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap(),
        "reviewer",
        "op-7".into(),
        123,
    );
    assert_eq!(op, Op {
        op_id: "op-7".into(),
        key: "evidence-fetched:refs/wuji/evidence/tip/ci:0123456789abcdef0123456789abcdef01234567".into(),
        kind: "evidence-fetched".into(),
        actor: "reviewer".into(),
        reason: "evidence-fetched klmnopqrstuvwxyzklmnopqrstuvwxyz creates refs/wuji/evidence/tip/ci at 0123456789abcdef0123456789abcdef01234567".into(),
        at: 123,
        moves: vec![RefMove {
            refname: "refs/wuji/evidence/tip/ci".into(),
            old: None,
            new: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        }],
    });
}
