use super::{parse_json_string, JsonError, JsonValue};

pub fn parse_json(text: &str) -> Result<JsonValue, JsonError> {
    let (value, end) = value(text, skip_ws(text, 0))?;
    let rest = skip_ws(text, end);
    if rest < text.len() {
        return Err(invalid(text, rest, "after the value"));
    }
    Ok(value)
}

fn value(text: &str, pos: usize) -> Result<(JsonValue, usize), JsonError> {
    match text.as_bytes().get(pos) {
        None => Err(JsonError::EndOfInput),
        Some(b'{') => object(text, pos + 1),
        Some(b'[') => array(text, pos + 1),
        Some(b'"') => parse_json_string(text, pos + 1).map(|(s, end)| (JsonValue::String(s), end)),
        Some(b'n') => literal(text, pos, "null", JsonValue::Null),
        Some(b't') => literal(text, pos, "true", JsonValue::Bool(true)),
        Some(b'f') => literal(text, pos, "false", JsonValue::Bool(false)),
        Some(b'-' | b'0'..=b'9') => number(text, pos),
        Some(_) => Err(invalid(text, pos, "where a value (object, array, string, null, boolean or number) belongs")),
    }
}

fn object(text: &str, pos: usize) -> Result<(JsonValue, usize), JsonError> {
    let mut pairs = Vec::new();
    let mut pos = skip_ws(text, pos);
    if text.as_bytes().get(pos) == Some(&b'}') {
        return Ok((JsonValue::Object(pairs), pos + 1));
    }
    loop {
        pos = expect(text, pos, b'"', "where a key belongs")?;
        let (key, end) = parse_json_string(text, pos)?;
        pos = expect(text, skip_ws(text, end), b':', "after a key")?;
        let (item, end) = value(text, skip_ws(text, pos))?;
        pairs.push((key, item));
        pos = skip_ws(text, end);
        if text.as_bytes().get(pos) == Some(&b'}') {
            return Ok((JsonValue::Object(pairs), pos + 1));
        }
        pos = skip_ws(text, expect(text, pos, b',', "after a member (',' or '}')")?);
    }
}

fn array(text: &str, pos: usize) -> Result<(JsonValue, usize), JsonError> {
    let mut items = Vec::new();
    let mut pos = skip_ws(text, pos);
    if text.as_bytes().get(pos) == Some(&b']') {
        return Ok((JsonValue::Array(items), pos + 1));
    }
    loop {
        let (item, end) = value(text, pos)?;
        items.push(item);
        pos = skip_ws(text, end);
        if text.as_bytes().get(pos) == Some(&b']') {
            return Ok((JsonValue::Array(items), pos + 1));
        }
        pos = skip_ws(text, expect(text, pos, b',', "after an item (',' or ']')")?);
    }
}

fn literal(text: &str, pos: usize, word: &str, value: JsonValue) -> Result<(JsonValue, usize), JsonError> {
    let rest = &text[pos..];
    if rest.starts_with(word) {
        return Ok((value, pos + word.len()));
    }
    if word.starts_with(rest) {
        return Err(JsonError::EndOfInput);
    }
    Err(JsonError::Invalid(format!("{rest:?} at byte {pos} is not {word}")))
}

fn number(text: &str, pos: usize) -> Result<(JsonValue, usize), JsonError> {
    let bytes = text.as_bytes();
    let start = pos + usize::from(bytes[pos] == b'-');
    let mut end = digit_end(bytes, start)?;
    let digits = &text[start..end];
    if digits.len() > 1 && digits.starts_with('0') {
        let written = &text[pos..end];
        return Err(JsonError::Invalid(format!("number {written} at byte {pos} has a leading zero")));
    }
    if bytes.get(end) == Some(&b'.') {
        end = digit_end(bytes, end + 1)?;
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        end += 1;
        if matches!(bytes.get(end), Some(b'+' | b'-')) {
            end += 1;
        }
        end = digit_end(bytes, end)?;
    }
    let raw = &text[pos..end];
    let value = match raw.parse::<u64>() {
        Ok(n) => JsonValue::Number(n),
        Err(_) => JsonValue::OtherNumber(raw.to_string()),
    };
    Ok((value, end))
}

fn digit_end(bytes: &[u8], start: usize) -> Result<usize, JsonError> {
    let mut end = start;
    while matches!(bytes.get(end), Some(b'0'..=b'9')) {
        end += 1;
    }
    if end == start {
        return Err(JsonError::Invalid(format!("expected a digit at byte {start}")));
    }
    Ok(end)
}

fn expect(text: &str, pos: usize, want: u8, place: &str) -> Result<usize, JsonError> {
    match text.as_bytes().get(pos) {
        None => Err(JsonError::EndOfInput),
        Some(&b) if b == want => Ok(pos + 1),
        Some(_) => Err(invalid(text, pos, place)),
    }
}

fn skip_ws(text: &str, pos: usize) -> usize {
    text.as_bytes()[pos..]
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
        .map_or(text.len(), |n| pos + n)
}

fn invalid(text: &str, pos: usize, place: &str) -> JsonError {
    let found = text[pos..].chars().next().unwrap_or_default();
    JsonError::Invalid(format!("unexpected {found:?} at byte {pos} {place}"))
}
