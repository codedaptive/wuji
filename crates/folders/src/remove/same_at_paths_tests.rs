use wuji_types::Oid;

use super::same_at_paths::same_at_paths;

#[test]
fn compares_every_changed_path_including_deletions() {
    let a = Some(Oid::parse(&"a".repeat(40)).unwrap());
    let b = Some(Oid::parse(&"b".repeat(40)).unwrap());
    for (pairs, expected) in [
        (vec![], false),
        (vec![(None, None)], true),
        (vec![(a.clone(), a.clone()), (None, None)], true),
        (vec![(None, a.clone())], false),
        (vec![(a.clone(), None)], false),
        (vec![(None, None), (a, b)], false),
    ] {
        assert_eq!(same_at_paths(&pairs), expected, "{pairs:?}");
    }
}
