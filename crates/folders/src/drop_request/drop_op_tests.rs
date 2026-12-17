// codechi:test rit
//! drop_op: the folder-drop op's every field, from literals, with and without kept refs and a snapshot ref.

use gitio::Oid;
use oplog::{Op, RefMove};

use super::drop_op;

const TIP: &str = "0123456789abcdef0123456789abcdef01234567";
const SNAP: &str = "fedcba9876543210fedcba9876543210fedcba98";
const ZERO: &str = "0000000000000000000000000000000000000000";
const BRANCH: &str = "refs/heads/req/folders/r1";
const SNAP_REF: &str = "refs/wuji/snap/folders/r1";
const KEPT_BRANCH: &str = "refs/wuji/dropped/folders/r1/op-2/branch";
const KEPT_SNAP: &str = "refs/wuji/dropped/folders/r1/op-2/snapshot";

/// (case, snapshot ref and its commit, kept refs and their commits, expected moves in order)
type Row = (&'static str, Option<(&'static str, &'static str)>, Vec<(&'static str, &'static str)>, Vec<RefMove>);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.to_string(), old: old.map(oid), new: oid(new) }
}

#[test]
fn creates_the_kept_refs_then_deletes_the_branch_and_snapshot_ref() {
    let rows: Vec<Row> = vec![
        ("nothing kept, no snapshot ref", None, vec![], vec![mv(BRANCH, Some(TIP), ZERO)]),
        (
            "nothing kept, snapshot ref deleted",
            Some((SNAP_REF, SNAP)),
            vec![],
            vec![mv(BRANCH, Some(TIP), ZERO), mv(SNAP_REF, Some(SNAP), ZERO)],
        ),
        (
            "branch and snapshot kept",
            Some((SNAP_REF, SNAP)),
            vec![(KEPT_BRANCH, TIP), (KEPT_SNAP, SNAP)],
            vec![
                mv(KEPT_BRANCH, None, TIP),
                mv(KEPT_SNAP, None, SNAP),
                mv(BRANCH, Some(TIP), ZERO),
                mv(SNAP_REF, Some(SNAP), ZERO),
            ],
        ),
    ];
    for (case, snap, kept, moves) in rows {
        let snap_oid = snap.map(|(name, hex)| (name, oid(hex)));
        let snap = snap_oid.as_ref().map(|(name, oid)| (*name, oid));
        let kept: Vec<(String, Oid)> = kept.into_iter().map(|(name, hex)| (name.to_string(), oid(hex))).collect();
        let op = drop_op("op-2".to_string(), "agent-b".to_string(), 7, BRANCH, &oid(TIP), snap, &kept).unwrap();
        let expected = Op {
            op_id: "op-2".to_string(),
            key: "folders:drop:refs/heads/req/folders/r1@0123456789abcdef0123456789abcdef01234567:op-2".to_string(),
            kind: "folder-drop".to_string(),
            actor: "agent-b".to_string(),
            reason: "drop folder branch refs/heads/req/folders/r1".to_string(),
            at: 7,
            moves,
        };
        assert_eq!(op, expected, "{case}");
    }
}
