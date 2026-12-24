// codechi:test zut

use super::is_fast_forward;
use wuji_types::Oid;

const INTEGRATION: &str = "1111111111111111111111111111111111111111";
const OTHER: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn one_parent_at_integration_is_a_fast_forward() {
    assert!(is_fast_forward(&[oid(INTEGRATION)], &oid(INTEGRATION)));
}

#[test]
fn one_parent_elsewhere_is_not() {
    assert!(!is_fast_forward(&[oid(OTHER)], &oid(INTEGRATION)));
}

#[test]
fn no_parent_is_not() {
    assert!(!is_fast_forward(&[], &oid(INTEGRATION)));
}

#[test]
fn two_parents_are_not_even_with_one_at_integration() {
    assert!(!is_fast_forward(&[oid(INTEGRATION), oid(OTHER)], &oid(INTEGRATION)));
    assert!(!is_fast_forward(&[oid(OTHER), oid(INTEGRATION)], &oid(INTEGRATION)));
}
