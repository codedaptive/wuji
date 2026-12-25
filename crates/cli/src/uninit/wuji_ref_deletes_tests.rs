// codechi:test rit
use wuji_types::{Oid, RefUpdate};
use super::wuji_ref_deletes;

#[test]
fn wuji_ref_deletes_cases() {
    let a = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let b = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    let rows = [
        (vec![], vec![]),
        (vec![(b.clone(), "refs/wuji/snap/z/r".into()), (a.clone(), "refs/heads/main".into()), (a.clone(), "refs/heads/req/z/r".into())],
         vec![RefUpdate { refname: "refs/heads/req/z/r".into(), new: zero.clone(), old: Some(a.clone()) },
              RefUpdate { refname: "refs/wuji/snap/z/r".into(), new: zero, old: Some(b) }]),
    ];
    for (input, expected) in rows {
        assert_eq!(wuji_ref_deletes(&input), expected);
    }
}
