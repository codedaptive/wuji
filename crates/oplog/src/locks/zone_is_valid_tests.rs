// codechi:test zut
use super::zone_is_valid;

#[test]
fn zone_is_valid_accepts_exactly_100_bytes() {
    for zone in ["a", "A-1._", &"a".repeat(100)] {
        assert!(zone_is_valid(zone), "zone {zone:?}");
    }
    for zone in ["", "a/b", "..", ".x", "a\\b", "a\0b", "a b", "é", &"a".repeat(101)] {
        assert!(!zone_is_valid(zone), "zone {zone:?}");
    }
}
