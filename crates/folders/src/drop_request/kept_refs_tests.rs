// codechi:test rit
//! kept_refs: which refs a drop keeps, by joined, present, saved and whether a gone folder's snapshot differs from the
//! tip, from literals (SPEC-folders WO-folders-5 "Drop").

use gitio::Oid;

use super::kept_refs;

const TIP: &str = "0123456789abcdef0123456789abcdef01234567";
const SNAP: &str = "fedcba9876543210fedcba9876543210fedcba98";
const BRANCH_REF: &str = "refs/wuji/dropped/folders/r1/op-7/branch";
const SNAP_REF: &str = "refs/wuji/dropped/folders/r1/op-7/snapshot";

/// (case, joined, present, saved, snapshot tree differs from the tip's, has a snapshot ref, expected (ref, commit) in
/// order)
type Row = (&'static str, bool, bool, bool, bool, bool, &'static [(&'static str, &'static str)]);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn keeps_the_branch_when_unjoined_and_the_snapshot_when_present_and_unsaved_or_gone_and_differing() {
    let rows: &[Row] = &[
        ("unjoined, saved", false, true, true, false, true, &[(BRANCH_REF, TIP)]),
        ("unjoined, unsaved", false, true, false, false, true, &[(BRANCH_REF, TIP), (SNAP_REF, SNAP)]),
        ("joined, unsaved", true, true, false, false, true, &[(SNAP_REF, SNAP)]),
        ("joined, saved", true, true, true, false, true, &[]),
        ("unjoined, gone, unsaved", false, false, false, false, true, &[(BRANCH_REF, TIP)]),
        ("joined, gone, unsaved", true, false, false, false, true, &[]),
        ("joined, unsaved, no snapshot ref", true, true, false, false, false, &[]),
        ("joined, gone, differs", true, false, false, true, true, &[(SNAP_REF, SNAP)]),
        ("unjoined, gone, differs", false, false, false, true, true, &[(BRANCH_REF, TIP), (SNAP_REF, SNAP)]),
        ("joined, gone, equal", true, false, true, false, true, &[]),
        ("unjoined, gone, equal", false, false, true, false, true, &[(BRANCH_REF, TIP)]),
        ("joined, present, saved, differs", true, true, true, true, true, &[]),
    ];
    for (case, joined, present, saved, differs, has_snap, expected) in rows {
        let snap = oid(SNAP);
        let snap_tip = has_snap.then_some(&snap);
        let kept =
            kept_refs("folders", "r1", "op-7", *joined, *present, *saved, *differs, &oid(TIP), snap_tip).unwrap();
        let expected: Vec<(String, Oid)> = expected.iter().map(|(name, hex)| (name.to_string(), oid(hex))).collect();
        assert_eq!(kept, expected, "{case}");
    }
}
