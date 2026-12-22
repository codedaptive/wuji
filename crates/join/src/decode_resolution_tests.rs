// codechi:test rit
//! decode_resolution: hand-written entries, the round trip through encode_resolution, and each refusal.

use crate::decode_resolution::decode_resolution;
use crate::encode_resolution::encode_resolution;
use gitio::Oid;

const SHA1: &str = "abcdef0123456789abcdef0123456789abcdef01";
const SHA256: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

#[test]
fn reads_one_id_and_one_newline_or_nothing() {
    let rows: [(&str, &str, Option<&str>); 10] = [
        ("sha1 entry", "abcdef0123456789abcdef0123456789abcdef01\n", Some(SHA1)),
        ("sha256 entry", "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\n", Some(SHA256)),
        ("no newline", "abcdef0123456789abcdef0123456789abcdef01", None),
        ("two newlines", "abcdef0123456789abcdef0123456789abcdef01\n\n", None),
        ("text after the newline", "abcdef0123456789abcdef0123456789abcdef01\nx", None),
        ("two lines", "abcdef0123456789abcdef0123456789abcdef01\nabcdef0123456789abcdef0123456789abcdef01\n", None),
        ("trailing space", "abcdef0123456789abcdef0123456789abcdef01 \n", None),
        ("not hex", "zzzzzz0123456789abcdef0123456789abcdef01\n", None),
        ("just a newline", "\n", None),
        ("empty", "", None),
    ];
    for (case, text, expected) in rows {
        assert_eq!(decode_resolution(text), expected.map(|hex| Oid::parse(hex).unwrap()), "{case}");
    }
}

#[test]
fn reads_back_what_encode_resolution_writes() {
    let ids = [
        SHA1,
        SHA256,
        "0000000000000000000000000000000000000000",
        "ffffffffffffffffffffffffffffffffffffffff",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    ];
    for hex in ids {
        let id = Oid::parse(hex).unwrap();
        assert_eq!(decode_resolution(&encode_resolution(&id)), Some(id), "{hex}");
    }
}
