// codechi:test zut

use super::{parse_json, write_json_value, JsonValue};

#[test]
fn write_json_value_round_trips() {
    let rows = [
        ("nested objects", r#"{"outer":{"inner":{"value":7}}}"#, "", r#"{"outer":{"inner":{"value":7}}}"#),
        ("empty array", "[]", "", "[]"),
        ("empty object", "{}", "", "{}"),
        ("arrays", r#"[[],{},[1,2],{"x":[]}]"#, "", r#"[[],{},[1,2],{"x":[]}]"#),
        ("duplicate keys in order", r#"{"b":1,"a":2,"b":3}"#, "", r#"{"b":1,"a":2,"b":3}"#),
        ("escaped strings", r#"{"q\"\\\n\t\u0001":"\"\\\n\t\u0001"}"#, "", r#"{"q\"\\\n\t\u0001":"\"\\\n\t\u0001"}"#),
        ("null", "null", "", "null"),
        ("true", "true", "", "true"),
        ("false", "false", "", "false"),
        ("zero", "0", "", "0"),
        ("large u64", "18446744073709551615", "", "18446744073709551615"),
        ("negative zero", "-0", "", "-0"),
        ("negative exponent", "1.5e-3", "", "1.5e-3"),
        ("evidence", r#"{"evidence":[-1,1.5,2e3,7]}"#, "", r#"{"evidence":[-1,1.5,2e3,7]}"#),
        ("mixed nesting", r#"{"a":[{"b":[null,true,false,0,18446744073709551615,"x",[],{}]}]}"#, "", r#"{"a":[{"b":[null,true,false,0,18446744073709551615,"x",[],{}]}]}"#),
        ("append", r#"{"a":[1]}"#, "x", r#"x{"a":[1]}"#),
    ];
    for (name, text, prefix, expected) in rows {
        let value = parse_json(text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        if text == "18446744073709551615" {
            assert_eq!(value, JsonValue::Number(18446744073709551615));
        }
        let mut out = String::from(prefix);
        write_json_value(&mut out, &value);
        assert_eq!(out, expected, "{name}");
    }
    for text in ["-1", "1.5", "1e3", "2e3", "18446744073709551616"] {
        let value = parse_json(text).unwrap();
        assert_eq!(value, JsonValue::OtherNumber(text.to_string()), "{text}");
        let mut out = String::new();
        write_json_value(&mut out, &value);
        assert_eq!(out, text);
    }
}
