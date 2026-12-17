// codechi:test rit
//! hotfix_op: the op with integration following and without, every field written out by hand.

use super::hotfix_op;
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

const O: &str = "1111111111111111111111111111111111111111";
const H: &str = "2222222222222222222222222222222222222222";
const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn moved(refname: &str) -> RefMove {
    RefMove { refname: refname.into(), old: Some(oid(O)), new: oid(H) }
}

#[test]
fn hotfix_op_rows() {
    let main = format!("publish-hotfix {ID} moves refs/heads/main from {O} to {H}");
    let rows = [
        ("origin only", false, main.clone(), vec![moved("refs/heads/main")]),
        (
            "integration follows",
            true,
            format!("{main} and refs/heads/integration from {O} to {H}"),
            vec![moved("refs/heads/main"), moved("refs/heads/integration")],
        ),
    ];
    for (case, follows, reason, moves) in rows {
        let change_id = ChangeId::parse(ID).unwrap();
        let (old, new) = (oid(O), oid(H));
        let op = hotfix_op("publish-hotfix", &refs(), &old, &new, follows, &change_id, "op-7".into(), "me@host", 42);
        let expected = Op {
            op_id: "op-7".into(),
            key: format!("publish-hotfix:refs/heads/main:{O}:{H}:op-7"),
            kind: "publish-hotfix".into(),
            actor: "me@host".into(),
            reason,
            at: 42,
            moves,
        };
        assert_eq!(op, expected, "{case}");
    }
}
