// codechi:test rit
//! decode_resolution_value: a round trip through encode_resolution_value over sha1 and sha256 ids with and without a
//! before, hand-written values read, each refusal starting with the value name, and another value's name answering
//! None.

use crate::decode_resolution_value::decode_resolution_value;
use crate::encode_resolution_value::encode_resolution_value;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn pair(key: &str, before: Option<&str>, after: &str) -> ResolutionPair {
    ResolutionPair { key: key.to_string(), before: before.map(oid), after: oid(after) }
}

#[test]
fn an_encoded_pair_reads_back() {
    let long_a = "a".repeat(64);
    let long_b = "0b".repeat(32);
    let pairs = [
        pair("0123abcd", Some(ONE), TWO),
        pair("k", None, TWO),
        pair("long", Some(&long_a), &long_b),
        pair("long-none", None, &long_a),
        pair("sha1-to-256", Some(ONE), &long_b),
    ];
    for expected in pairs {
        let (name, value) = encode_resolution_value(&expected);
        assert_eq!(decode_resolution_value(&name, &value), Some(Ok(expected.clone())), "{name}");
    }
}

#[test]
fn a_hand_written_value_reads_into_the_pair() {
    assert_eq!(
        decode_resolution_value("resolution abc", &format!("none {TWO}")),
        Some(Ok(pair("abc", None, TWO)))
    );
    assert_eq!(
        decode_resolution_value("resolution abc", &format!("{ONE} {TWO}")),
        Some(Ok(pair("abc", Some(ONE), TWO)))
    );
}

#[test]
fn a_bad_key_or_value_is_refused_naming_the_value() {
    let good = format!("{ONE} {TWO}");
    let rows = [
        ("resolution ", good.clone()),
        ("resolution a b", good.clone()),
        ("resolution k", TWO.to_string()),
        ("resolution k", format!("{ONE}  {TWO}")),
        ("resolution k", format!("{ONE} {TWO} {TWO}")),
        ("resolution k", format!(" {ONE} {TWO}")),
        ("resolution k", format!("{ONE} {TWO} ")),
        ("resolution k", format!("NONE {TWO}")),
        ("resolution k", format!("abc {TWO}")),
        ("resolution k", format!("{ONE} none")),
        ("resolution k", format!("{ONE} {}", "A".repeat(40))),
        ("resolution k", String::new()),
    ];
    for (name, value) in rows {
        let answer = decode_resolution_value(name, &value);
        let Some(Err(reason)) = &answer else {
            panic!("{name:?} {value:?} must be refused, got {answer:?}");
        };
        assert!(reason.starts_with(&format!("{name}: ")), "{reason}");
    }
}

#[test]
fn another_values_name_is_none() {
    for name in ["join_state", "base_after", "resolution", "resolutions k", "Resolution k"] {
        assert_eq!(decode_resolution_value(name, &format!("{ONE} {TWO}")), None, "{name}");
    }
}
