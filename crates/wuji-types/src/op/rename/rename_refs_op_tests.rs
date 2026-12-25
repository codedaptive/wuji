// codechi:test zut
use crate::{rename_refs_op, Oid, Op, RefMove};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const ZERO: &str = "0000000000000000000000000000000000000000";

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove {
        refname: refname.to_string(),
        old: old.map(|hex| Oid::parse(hex).unwrap()),
        new: Oid::parse(new).unwrap(),
    }
}

#[test]
fn the_op_carries_its_moves_and_a_key_of_the_deleted_refs() {
    for (label, moves, key) in [
        (
            "two renamed refs",
            vec![
                mv("refs/wuji/a", None, A),
                mv("refs/mortar/a", Some(A), ZERO),
                mv("refs/wuji-backup/b", None, C),
                mv("refs/mortar-backup/b", Some(C), ZERO),
            ],
            "rename-refs:refs/mortar/a=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,refs/mortar-backup/b=cccccccccccccccccccccccccccccccccccccccc",
        ),
        ("no moves", vec![], "rename-refs:"),
    ] {
        let expected = Op {
            op_id: "op-1".to_string(),
            key: key.to_string(),
            kind: "rename-refs".to_string(),
            actor: "agent-a".to_string(),
            reason: "the rename's move: refs/mortar/* and refs/mortar-backup/* to refs/wuji/* and refs/wuji-backup/*"
                .to_string(),
            at: 1763030400,
            moves: moves.clone(),
        };
        assert_eq!(rename_refs_op(moves, "op-1".to_string(), 1763030400, "agent-a"), expected, "{label}");
    }
}
