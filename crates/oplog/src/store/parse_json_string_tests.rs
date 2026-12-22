// codechi:test zut

use super::{parse_json_string, JsonError};

fn parse(text: &str) -> Result<(String, usize), JsonError> {
    parse_json_string(text, 1)
}

fn invalid(text: &str) -> bool {
    matches!(parse(text), Err(JsonError::Invalid(_)))
}

#[test]
fn plain_string_and_end_position() {
    assert_eq!(parse(r#""ab""#), Ok(("ab".to_string(), 4)));
    assert_eq!(parse(r#""""#), Ok((String::new(), 2)));
    assert_eq!(parse(r#""a",1"#), Ok(("a".to_string(), 3)));
    assert_eq!(
        parse(r#""\"\\\/\b\f\n\r\t""#),
        Ok(("\"\\/\u{8}\u{c}\n\r\t".to_string(), 18))
    );
    assert_eq!(parse(r#""\u0041\u00e9\u00E9""#), Ok(("Aéé".to_string(), 20)));
    assert_eq!(parse(r#""\u0000""#), Ok(("\u{0}".to_string(), 8)));
    assert_eq!(parse(r#""\uD83D\uDE00""#), Ok(("😀".to_string(), 14)));
    assert_eq!(parse(r#""\ud83d\ude00x""#), Ok(("😀x".to_string(), 15)));
    assert_eq!(parse("\"é主\u{2028}\""), Ok(("é主\u{2028}".to_string(), 10)));
    assert!(invalid(r#""\uDE00""#));
    assert!(invalid(r#""\uD83Dx""#));
    assert!(invalid(r#""\uD83D\n""#));
    assert!(invalid(r#""\uD83D\u0041""#));
    assert!(invalid(r#""\uD83D\uD83D""#));
    assert!(invalid("\"a\nb\""));
    assert!(invalid("\"a\tb\""));
    assert!(invalid("\"\u{1f}\""));
    assert!(invalid(r#""\x""#));
    assert!(invalid(r#""\é""#));
    assert!(invalid(r#""\u00g0""#));
    assert!(invalid(r#""\u12""#));
    for text in [
        "\"",
        "\"abc",
        "\"ab\\",
        "\"\\u",
        "\"\\u00",
        "\"\\uD83D",
        "\"\\uD83D\\",
        "\"\\uD83D\\u",
        "\"\\uD83D\\uDE",
        "\"\\uD83D\\uDE00",
    ] {
        assert_eq!(parse(text), Err(JsonError::EndOfInput), "{text:?}");
    }
}
