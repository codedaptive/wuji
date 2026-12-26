// codechi:test zut
use verbs::report::OutValue;

use super::text_field;

#[test]
fn text_field_pairs_the_name_with_the_value_as_text() {
    assert_eq!(text_field("tip", 42), ("tip".to_string(), OutValue::Text("42".to_string())));
}
