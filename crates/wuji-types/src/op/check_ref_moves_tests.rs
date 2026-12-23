// codechi:test zut
use crate::{Oid, OplogError, RefMove};

#[test]
fn check_ref_moves() {
    let new = Oid::parse(&"a".repeat(40)).unwrap();
    for (names, expected) in [
        (vec![""], Some(("", "is empty"))),
        (vec!["refs/a\0b"], Some(("refs/a\0b", "holds a NUL"))),
        (vec!["heads/main"], Some(("heads/main", "is not a full ref name (it must start with refs/)"))),
        (vec!["refs/heads/main", "refs/tags/v1"], None),
        (vec!["refs/a", "refs/b\0", "short"], Some(("refs/b\0", "holds a NUL"))),
    ] {
        let moves: Vec<_> = names.iter().map(|&name| RefMove {
            refname: name.into(), old: None, new: new.clone(),
        }).collect();
        match (super::check_ref_moves(&moves), expected) {
            (Ok(()), None) => (),
            (Err(OplogError::BadMove { refname, reason }), Some(want)) => {
                assert_eq!((refname.as_str(), reason.as_str()), want, "{names:?}");
            }
            other => panic!("{names:?}: {other:?}"),
        }
    }
}
