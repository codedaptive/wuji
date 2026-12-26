// codechi:test zut
use super::{branch_lock_key, zone_is_valid};

#[test]
fn branch_lock_key_maps_each_byte_and_cuts_to_100() {
    let long_name = "a".repeat(150);
    let long_key = "a".repeat(100);
    for (name, expected) in [
        ("main", "main"),
        ("a/b", "a_b"),
        ("a_b", "a_b"),
        ("é", "__"),
        (&long_name, &long_key),
        ("feat/x.y-z", "feat_x.y-z"),
    ] {
        let key = branch_lock_key(name);
        assert_eq!(key, expected, "name {name:?}");
        assert_eq!(key.len(), expected.len(), "name {name:?}");
        assert!(zone_is_valid(&key), "name {name:?}, key {key:?}");
    }
}
