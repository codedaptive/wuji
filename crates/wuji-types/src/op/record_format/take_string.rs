use crate::JsonValue;

pub fn take_string(slot: Option<JsonValue>, name: &str) -> Result<String, String> {
    match slot {
        Some(JsonValue::String(s)) => Ok(s),
        Some(_) => Err(format!("{name} is not a string")),
        None => Err(format!("missing key {name:?}")),
    }
}
