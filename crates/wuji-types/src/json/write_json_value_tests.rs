// codechi:test zut

use super::{parse_json, write_json_value};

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
        ("mixed nesting", r#"{"a":[{"b":[null,true,false,0,18446744073709551615,"x",[],{}]}]}"#, "", r#"{"a":[{"b":[null,true,false,0,18446744073709551615,"x",[],{}]}]}"#),
        ("append", r#"{"a":[1]}"#, "x", r#"x{"a":[1]}"#),
    ];
    for (name, text, prefix, expected) in rows {
        let value = parse_json(text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let mut out = String::from(prefix);
        write_json_value(&mut out, &value);
        assert_eq!(out, expected, "{name}");
    }
}
