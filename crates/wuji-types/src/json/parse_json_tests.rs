// codechi:test zut

use super::{parse_json, JsonError, JsonValue};

fn s(text: &str) -> JsonValue {
    JsonValue::String(text.to_string())
}

fn invalid(text: &str) -> bool {
    matches!(parse_json(text), Err(JsonError::Invalid(_)))
}

#[test]
fn scalars() {
    assert_eq!(parse_json("null"), Ok(JsonValue::Null));
    assert_eq!(parse_json("0"), Ok(JsonValue::Number(0)));
    assert_eq!(parse_json("1763030400"), Ok(JsonValue::Number(1763030400)));
    assert_eq!(
        parse_json("18446744073709551615"),
        Ok(JsonValue::Number(18446744073709551615))
    );
    assert_eq!(parse_json(r#""a\nb""#), Ok(s("a\nb")));
    assert_eq!(parse_json("{}"), Ok(JsonValue::Object(Vec::new())));
    assert_eq!(parse_json("[]"), Ok(JsonValue::Array(Vec::new())));
    assert_eq!(parse_json("[ ]"), Ok(JsonValue::Array(Vec::new())));
    assert_eq!(parse_json("{ }"), Ok(JsonValue::Object(Vec::new())));
    assert_eq!(
        parse_json(" \t\r\n{ \"a\" : [ 1 , null , { } ] ,\n\"b\":\"x\" } \n"),
        Ok(JsonValue::Object(vec![
            (
                "a".to_string(),
                JsonValue::Array(vec![
                    JsonValue::Number(1),
                    JsonValue::Null,
                    JsonValue::Object(Vec::new()),
                ])
            ),
            ("b".to_string(), s("x")),
        ]))
    );
    assert_eq!(
        parse_json(r#"{"z":1,"a":2,"z":3}"#),
        Ok(JsonValue::Object(vec![
            ("z".to_string(), JsonValue::Number(1)),
            ("a".to_string(), JsonValue::Number(2)),
            ("z".to_string(), JsonValue::Number(3)),
        ]))
    );
    for text in ["-1", "1.5", "1e3", "1E3", "18446744073709551616", "-0", "2e3", "1.5e-3", "-2.5E+10"] {
        assert_eq!(parse_json(text), Ok(JsonValue::OtherNumber(text.to_string())), "{text:?}");
    }
    for text in ["01", "00", "-01", "+1", "[01]", "-", "-x", "1.", "1.x", ".5", "1e", "1e+", "1E-"] {
        assert!(invalid(text), "{text:?}");
    }
    assert_eq!(
        parse_json("012"),
        Err(JsonError::Invalid("number 012 at byte 0 has a leading zero".to_string()))
    );
    assert_eq!(
        parse_json("-01"),
        Err(JsonError::Invalid("number -01 at byte 0 has a leading zero".to_string()))
    );
    for text in [
        "nux",
        "nulL",
        "{} x",
        "null null",
        "{\"a\":1,}",
        "[1,]",
        "[,1]",
        "{1:2}",
        "{\"a\" 1}",
        "{\"a\":1 \"b\":2}",
        "[1 2]",
        "'a'",
        "é",
    ] {
        assert!(invalid(text), "{text:?}");
    }
    for text in [
        "",
        "   ",
        "{",
        "{\"a\"",
        "{\"a\" ",
        "{\"a\":",
        "{\"a\":1",
        "{\"a\":1,",
        "{\"a\":1, ",
        "{\"a\":\"x",
        "[",
        "[1",
        "[1,",
        "[[",
        "n",
        "nu",
        "nul",
        "{\"a\":nu",
        "t",
        "tr",
        "tru",
        "f",
        "fals",
        "[tru",
        "{\"a\":fal",
    ] {
        assert_eq!(parse_json(text), Err(JsonError::EndOfInput), "{text:?}");
    }
    assert_eq!(parse_json("true"), Ok(JsonValue::Bool(true)));
    assert_eq!(parse_json("false"), Ok(JsonValue::Bool(false)));
    assert_eq!(parse_json(" \t\ntrue \r\n"), Ok(JsonValue::Bool(true)));
    assert_eq!(parse_json("\n false\t"), Ok(JsonValue::Bool(false)));
    assert_eq!(
        parse_json("[true,false,null]"),
        Ok(JsonValue::Array(vec![JsonValue::Bool(true), JsonValue::Bool(false), JsonValue::Null]))
    );
    assert_eq!(
        parse_json(r#"{"a":true,"b":false}"#),
        Ok(JsonValue::Object(vec![
            ("a".to_string(), JsonValue::Bool(true)),
            ("b".to_string(), JsonValue::Bool(false)),
        ]))
    );
    for text in [
        "trux",
        "True",
        "tRUE",
        "FALSE",
        "falsey",
        "truex",
        "[truex]",
        "{\"a\":tru}",
        "t rue",
        "{true:1}",
    ] {
        assert!(invalid(text), "{text:?}");
    }
}
