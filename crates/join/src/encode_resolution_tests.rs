// codechi:test rit
//! encode_resolution: an entry's text written out by hand.

use crate::encode_resolution::encode_resolution;
use gitio::Oid;

#[test]
fn writes_the_hex_and_one_newline() {
    let rows = [
        ("abcdef0123456789abcdef0123456789abcdef01", "abcdef0123456789abcdef0123456789abcdef01\n"),
        (
            "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
            "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\n",
        ),
    ];
    for (hex, expected) in rows {
        assert_eq!(encode_resolution(&Oid::parse(hex).unwrap()), expected, "{hex}");
    }
}
