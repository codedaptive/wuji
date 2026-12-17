// codechi:test rit
//! resolution_name: store names written out by hand, and None for each side missing.

use crate::resolution_name::resolution_name;
use gitio::Oid;

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const C: &str = "abcdef0123456789abcdef0123456789abcdef01";
const LONG: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

/// A case: its name, the base, ours and theirs blobs, and the name expected.
type Row<'a> = (&'a str, Option<&'a Oid>, Option<&'a Oid>, Option<&'a Oid>, Option<&'a str>);

#[test]
fn names_each_key_or_none() {
    let (a, b, c, long) = (oid(A), oid(B), oid(C), oid(LONG));
    let rows: [Row; 6] = [
        (
            "full sha1 key",
            Some(&a),
            Some(&b),
            Some(&c),
            Some("1111111111111111111111111111111111111111-2222222222222222222222222222222222222222-abcdef0123456789abcdef0123456789abcdef01"),
        ),
        (
            "sides keep their order",
            Some(&c),
            Some(&a),
            Some(&b),
            Some("abcdef0123456789abcdef0123456789abcdef01-1111111111111111111111111111111111111111-2222222222222222222222222222222222222222"),
        ),
        (
            "sha256 ids at full length",
            Some(&long),
            Some(&long),
            Some(&a),
            Some("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff-00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff-1111111111111111111111111111111111111111"),
        ),
        ("no base", None, Some(&b), Some(&c), None),
        ("no ours", Some(&a), None, Some(&c), None),
        ("no theirs", Some(&a), Some(&b), None, None),
    ];
    for (case, base, ours, theirs, expected) in rows {
        assert_eq!(resolution_name(base, ours, theirs).as_deref(), expected, "{case}");
    }
}
