//! kept_refs: which refs a drop keeps, by joined, present and saved, from literals (SPEC-folders WO-folders-5 "Drop").

use gitio::Oid;

use super::kept_refs;

const TIP: &str = "0123456789abcdef0123456789abcdef01234567";
const SNAP: &str = "fedcba9876543210fedcba9876543210fedcba98";
const BRANCH_REF: &str = "refs/wuji/dropped/folders/r1/op-7/branch";
const SNAP_REF: &str = "refs/wuji/dropped/folders/r1/op-7/snapshot";

/// (case, joined, present, saved, has a snapshot ref, expected (ref, commit) in order)
type Row = (&'static str, bool, bool, bool, bool, &'static [(&'static str, &'static str)]);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn keeps_the_branch_when_unjoined_and_the_snapshot_when_present_and_unsaved() {
    let rows: &[Row] = &[
        ("unjoined, saved", false, true, true, true, &[(BRANCH_REF, TIP)]),
        ("unjoined, unsaved", false, true, false, true, &[(BRANCH_REF, TIP), (SNAP_REF, SNAP)]),
        ("joined, unsaved", true, true, false, true, &[(SNAP_REF, SNAP)]),
        ("joined, saved", true, true, true, true, &[]),
        ("unjoined, gone, unsaved", false, false, false, true, &[(BRANCH_REF, TIP)]),
        ("joined, gone, unsaved", true, false, false, true, &[]),
        ("joined, unsaved, no snapshot ref", true, true, false, false, &[]),
    ];
    for (case, joined, present, saved, has_snap, expected) in rows {
        let snap = oid(SNAP);
        let snap_tip = has_snap.then_some(&snap);
        let kept = kept_refs("folders", "r1", "op-7", *joined, *present, *saved, &oid(TIP), snap_tip).unwrap();
        let expected: Vec<(String, Oid)> = expected.iter().map(|(name, hex)| (name.to_string(), oid(hex))).collect();
        assert_eq!(kept, expected, "{case}");
    }
}
