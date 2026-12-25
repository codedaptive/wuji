//! The user config's answer for the "[ccwuji] tokens saved" line.

use wuji_types::{parse_json, JsonValue};

/// What `config` (the text of the user's config.json) says about the line: the last top-level "savings_line" member
/// holding a boolean, read with oplog::parse_json; members of nested values do not count, and keys match after their
/// escapes are decoded. None, so the next rule in savings_line_shown decides, for no file (None), no such member,
/// only non-boolean values, a top level that is not an object, or text that does not parse. parse_json refuses
/// negative numbers, fractions, exponents, integers over u64 and lone surrogates, so a file holding one of those
/// reads as unparsable and does not answer.
pub fn savings_line_on(config: Option<&str>) -> Option<bool> {
    let Some(Ok(JsonValue::Object(members))) = config.map(parse_json) else {
        return None;
    };
    members.iter().rev().find_map(|(key, value)| match value {
        JsonValue::Bool(b) if key == "savings_line" => Some(*b),
        _ => None,
    })
}
