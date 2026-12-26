// codechi:test zut

use super::kept_on_values::kept_on_values;
use wuji_types::ContentOn;

#[test]
fn kept_on_values_records_only_the_joined_branch() {
    for (on, expected) in [
        (Some(ContentOn::Zone), vec![("kept.on".to_string(), "zone".to_string())]),
        (Some(ContentOn::Origin), vec![("kept.on".to_string(), "origin".to_string())]),
        (Some(ContentOn::Parent), vec![("kept.on".to_string(), "parent".to_string())]),
        (None, vec![]),
    ] {
        assert_eq!(kept_on_values(on), expected, "{on:?}");
    }
}
