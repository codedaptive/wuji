// codechi:test zut
use crate::{rename_ref_moves, Oid, RefMove};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const ZERO: &str = "0000000000000000000000000000000000000000";
const D64: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const ZERO64: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.to_string(), old: old.map(oid), new: oid(new) }
}

#[test]
fn each_old_ref_is_created_under_its_new_name_then_deleted() {
    for (label, refs, expected) in [
        ("no refs", vec![], vec![]),
        (
            "old, other and backup refs",
            vec![(A, "refs/mortar/a"), (B, "refs/heads/x"), (C, "refs/mortar-backup/b")],
            vec![
                mv("refs/wuji/a", None, A),
                mv("refs/mortar/a", Some(A), ZERO),
                mv("refs/wuji-backup/b", None, C),
                mv("refs/mortar-backup/b", Some(C), ZERO),
            ],
        ),
        (
            "64-hex id",
            vec![(D64, "refs/mortar/a")],
            vec![mv("refs/wuji/a", None, D64), mv("refs/mortar/a", Some(D64), ZERO64)],
        ),
    ] {
        let refs: Vec<(Oid, String)> = refs.into_iter().map(|(hex, name)| (oid(hex), name.to_string())).collect();
        assert_eq!(rename_ref_moves(&refs).unwrap(), expected, "{label}");
    }
}
