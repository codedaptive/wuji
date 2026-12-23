// codechi:test zut
use crate::{Oid, RefMove};

#[test]
fn move_changes() {
    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    for (old, new, expected) in [
        (None, zero, false),
        (None, a.clone(), true),
        (Some(a.clone()), a.clone(), false),
        (Some(a), b, true),
    ] {
        let movement = RefMove { refname: "refs/a".into(), old, new };
        assert_eq!(super::move_changes(&movement), expected, "{movement:?}");
    }
}
