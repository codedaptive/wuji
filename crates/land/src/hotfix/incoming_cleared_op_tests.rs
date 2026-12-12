// codechi:test zut
use super::incoming_cleared_op;
use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

#[test]
fn incoming_cleared_op_rows() {
    let change = ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap();
    for (hotfix, record, zero) in [
        (
            "1111111111111111111111111111111111111111",
            "2222222222222222222222222222222222222222",
            "0000000000000000000000000000000000000000",
        ),
        (
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ),
    ] {
        let h = Oid::parse(hotfix).unwrap();
        let proof = Oid::parse(record).unwrap();
        let delete = Oid::parse(zero).unwrap();
        let commit = format!("refs/wuji/incoming/{hotfix}/commit");
        let evidence = format!("refs/wuji/incoming/{hotfix}/evidence/proof");
        let listed = vec![(h.clone(), commit.clone()), (proof.clone(), evidence.clone())];
        let actual = incoming_cleared_op(&h, listed, &change, "me", "op-7".into(), 42);
        let expected = Op {
            key: format!("incoming-cleared:refs/wuji/incoming/{hotfix}/:op-7"),
            op_id: "op-7".into(),
            kind: "incoming-cleared".into(),
            actor: "me".into(),
            reason: format!("incoming-cleared klmnopqrstuvwxyzklmnopqrstuvwxyz deletes refs/wuji/incoming/{hotfix}/"),
            at: 42,
            moves: vec![
                RefMove { refname: commit, old: Some(h), new: delete.clone() },
                RefMove { refname: evidence, old: Some(proof), new: delete },
            ],
        };
        assert_eq!(actual, expected, "{hotfix}");
    }
}
