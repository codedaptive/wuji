// codechi:test zut
use crate::Oid;

#[test]
fn short_id_is_the_first_12_hex_digits() {
    for (hex, expected) in [
        ("123456789abcdef0123456789abcdef012345678", "123456789abc"),
        ("fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210", "fedcba987654"),
    ] {
        assert_eq!(Oid::parse(hex).unwrap().short_id(), expected, "id={hex}");
    }
}
