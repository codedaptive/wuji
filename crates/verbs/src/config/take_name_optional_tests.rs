// codechi:test zut

use wuji_types::JsonValue as V;

use super::take_name_optional;

#[test]
fn an_optional_name_is_absent_taken_or_refused() {
    let rows = [
        ("absent", None, Ok(None)),
        ("present", Some(V::String("main".to_string())), Ok(Some("main".to_string()))),
        ("empty", Some(V::String(String::new())), Err("remote is empty; it must name something".to_string())),
        ("null", Some(V::Null), Err("remote is not a string".to_string())),
        ("number", Some(V::Number(1)), Err("remote is not a string".to_string())),
    ];
    for (case, slot, expected) in rows {
        assert_eq!(take_name_optional(slot, "remote"), expected, "{case}");
    }
}
