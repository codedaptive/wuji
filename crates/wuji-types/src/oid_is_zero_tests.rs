// codechi:test zut
use crate::Oid;

#[test]
fn is_zero_only_for_all_zero_ids() {
    for (text, expected) in [
        ("0000000000000000000000000000000000000000", true),
        ("0000000000000000000000000000000000000000000000000000000000000000", true),
        ("0000000000000000000000000000000000000001", false),
        ("1000000000000000000000000000000000000000000000000000000000000000", false),
        ("fedcba9876543210fedcba9876543210fedcba98", false),
    ] {
        assert_eq!(Oid::parse(text).unwrap().is_zero(), expected, "{text}");
    }
}
