//! The user config's answer for the "[ccwuji] tokens saved" line.

use wuji_types::{parse_json, JsonValue};

pub fn savings_line_on(config: Option<&str>) -> Option<bool> {
    let Some(Ok(JsonValue::Object(members))) = config.map(parse_json) else {
        return None;
    };
    members.iter().rev().find_map(|(key, value)| match value {
        JsonValue::Bool(b) if key == "savings_line" => Some(*b),
        _ => None,
    })
}
