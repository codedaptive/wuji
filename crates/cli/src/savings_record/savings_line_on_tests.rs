// codechi:test zut
//! savings_line_on: the last top-level boolean "savings_line" answers; anything else does not answer.

use super::savings_line_on;

const OTHERS: &str = r#"{"s": "a \"q\" \\ \/ \b\f\n\r\t é 🌱 é", "z": 0, "i": 12, "big": 18446744073709551615,
    "t": true, "f": false, "u": null, "a": [1, "x", [], {}, [true, null]], "o": {"k": {"savings_line": true}},
    "savings_line": false, "after": [{"x": 3}], "empty": ""}"#;

#[test]
fn savings_line_on_answers() {
    let rows: &[(Option<&str>, Option<bool>)] = &[
        // A boolean answers; the last boolean wins, a later non-boolean does not count.
        (Some(r#"{"savings_line": false}"#), Some(false)),
        (Some(r#"{"other": 1, "savings_line": false}"#), Some(false)),
        (Some(r#"{"savings_line": true}"#), Some(true)),
        (Some(" \n\t{ \r\n\"savings_line\" :\tfalse\n}\r\n "), Some(false)),
        (Some(r#"{"savings_line": false, "savings_line": true}"#), Some(true)),
        (Some(r#"{"savings_line": true, "savings_line": false}"#), Some(false)),
        (Some(r#"{"savings_line": false, "savings_line": 0}"#), Some(false)),
        (Some(r#"{"savings_line": true, "savings_line": null}"#), Some(true)),
        (Some(OTHERS), Some(false)),
        // No file, no such key, a nested key, a near-miss key or only non-boolean values: no answer.
        (None, None),
        (Some("{}"), None),
        (Some(r#"{"savings_line": 0}"#), None),
        (Some(r#"{"savings_line": null}"#), None),
        (Some(r#"{"savings_line": "false"}"#), None),
        (Some(r#"{"savings_line": [false]}"#), None),
        (Some(r#"{"savings_line": {}}"#), None),
        (Some(r#"{"a":{"savings_line":false}}"#), None),
        (Some(r#"{"a":[{"savings_line":true}]}"#), None),
        (Some(r#"{"savings_lin": false, "Savings_line": false}"#), None),
        // A top level that is not an object: no answer.
        (Some("[]"), None),
        (Some("false"), None),
        (Some("[{\"savings_line\": false}]"), None),
        (Some("\"savings_line\""), None),
        (Some("0"), None),
        (Some("null"), None),
        // Text that does not parse, including what parse_json refuses: no answer.
        (Some(r#"{"savings_line": fals"#), None),
        (Some(""), None),
        (Some("   "), None),
        (Some("{"), None),
        (Some(r#"{"savings_line": false} x"#), None),
        (Some(r#"{"savings_line": true}{}"#), None),
        (Some(r#"{"savings_line": false, "a": "\x"}"#), None),
        (Some(r#"{"savings_line": false, "a": "\u12g4"}"#), None),
        (Some(r#"{"savings_line": false,}"#), None),
        (Some(r#"{"savings_line" false}"#), None),
        (Some(r#"{savings_line: false}"#), None),
        (Some(r#"{"savings_line": false, "a": [1,]}"#), None),
        (Some(r#"{"savings_line": false, "a": 01}"#), None),
        (Some(r#"{"savings_line": false, "a": 1.}"#), None),
        (Some(r#"{"savings_line": false, "a": 1e}"#), None),
        (Some(r#"{"savings_line": false, "a": +1}"#), None),
        (Some(r#"{"savings_line": false, "a": -}"#), None),
        (Some("{\"savings_line\": false, \"a\": \"raw\ttab\"}"), None),
        (Some(r#"{"savings_line": false, "a": "unclosed}"#), None),
        (Some(r#"{"savings_line": false, "a": nul}"#), None),
        (Some(r#"{"savings_line": true, "a": True}"#), None),
        (Some(r#"{"savings_line": false, "x": -3}"#), None),
        (Some(r#"{"savings_line": false, "x": 1.5}"#), None),
        (Some(r#"{"savings_line": true, "x": 2e3}"#), None),
        (Some(r#"{"savings_line": false, "x": 18446744073709551616}"#), None),
        (Some(r#"{"savings_line": false, "x": "\uD800"}"#), None),
    ];
    let failures: Vec<_> = rows
        .iter()
        .filter_map(|(text, want)| {
            let got = savings_line_on(*text);
            (got != *want).then(|| format!("{text:?}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
