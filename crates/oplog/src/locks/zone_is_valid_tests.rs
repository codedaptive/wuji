// codechi:test zut

use super::zone_is_valid;

#[test]
fn zone_is_valid_accepts_exactly_100_bytes() {
    assert!(zone_is_valid(&"a".repeat(100)));
}

#[test]
fn zone_is_valid_refuses_bad_zones() {
    for zone in ["", "a/b", "..", ".x", "a\\b", "a\0b", "a b", "a".repeat(101).as_str()] {
        assert!(!zone_is_valid(zone), "zone {zone:?}");
    }
}
