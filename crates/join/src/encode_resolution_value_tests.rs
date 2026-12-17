// codechi:test rit
//! encode_resolution_value: the name and value written by hand for a pair with a before, one without, and a
//! sha256-length pair.

use crate::encode_resolution_value::encode_resolution_value;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn a_pair_is_its_key_after_the_prefix_and_its_two_blobs() {
    let sha256 = "ab".repeat(32);
    let rows = [
        (
            ResolutionPair {
                key: "0123abcd".to_string(),
                before: Some(oid("1111111111111111111111111111111111111111")),
                after: oid("2222222222222222222222222222222222222222"),
            },
            "resolution 0123abcd",
            "1111111111111111111111111111111111111111 2222222222222222222222222222222222222222".to_string(),
        ),
        (
            ResolutionPair {
                key: "k".to_string(),
                before: None,
                after: oid("3333333333333333333333333333333333333333"),
            },
            "resolution k",
            "none 3333333333333333333333333333333333333333".to_string(),
        ),
        (
            ResolutionPair { key: "long".to_string(), before: Some(oid(&sha256)), after: oid(&sha256) },
            "resolution long",
            format!("{sha256} {sha256}"),
        ),
    ];
    for (pair, name, value) in rows {
        assert_eq!(encode_resolution_value(&pair), (name.to_string(), value.clone()), "{name}");
    }
}
