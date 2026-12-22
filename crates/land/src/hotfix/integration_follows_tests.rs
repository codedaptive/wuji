// codechi:test rit
//! integration_follows: with and without a landing in flight, integration at origin or elsewhere.

use super::integration_follows;
use gitio::Oid;

const O: &str = "1111111111111111111111111111111111111111";
const I: &str = "2222222222222222222222222222222222222222";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn integration_follows_rows() {
    // (case, landing in flight, integration, expected)
    let rows = [
        ("no landing, integration at origin", false, O, true),
        ("no landing, integration elsewhere", false, I, false),
        ("landing in flight, integration at origin", true, O, false),
        ("landing in flight, integration elsewhere", true, I, false),
    ];
    for (case, landing, integration, expected) in rows {
        assert_eq!(integration_follows(landing, &oid(integration), &oid(O)), expected, "{case}");
    }
}
