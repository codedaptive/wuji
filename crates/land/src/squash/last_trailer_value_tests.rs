// codechi:test zut
//! last_trailer_value: the value of a key that is present; None for an absent key and an empty list; keys match in
//! any ASCII case; a repeated key gives its last value; a key that only starts the same is not a match.

use super::last_trailer_value;

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn a_present_key_gives_its_value() {
    let trailers = pairs(&[("Wuji-Zone", "land"), ("Wuji-Squash-Of", "4444444444444444444444444444444444444444")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Zone"), Some("land"));
}

#[test]
fn an_absent_key_is_none() {
    let trailers = pairs(&[("Wuji-Zone", "land")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Squash-Of"), None);
}

#[test]
fn an_empty_list_is_none() {
    assert_eq!(last_trailer_value(&[], "Wuji-Zone"), None);
}

#[test]
fn a_lowercase_key_is_found() {
    let trailers = pairs(&[("wuji-zone", "land")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Zone"), Some("land"));
}

#[test]
fn a_mixed_case_key_is_found() {
    let trailers = pairs(&[("WUJI-zone", "land")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Zone"), Some("land"));
}

#[test]
fn a_repeated_key_gives_the_last_value() {
    let trailers = pairs(&[("Wuji-Zone", "join"), ("Signed-off-by", "a"), ("Wuji-Zone", "land")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Zone"), Some("land"));
}

#[test]
fn a_key_that_only_starts_the_same_is_not_a_match() {
    let trailers = pairs(&[("Wuji-Zone-Old", "join"), ("Wuji-Zon", "x")]);
    assert_eq!(last_trailer_value(&trailers, "Wuji-Zone"), None);
}
