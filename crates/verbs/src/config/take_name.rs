use wuji_types::JsonValue;

pub(crate) fn take_name(slot: Option<JsonValue>, key: &str) -> Result<String, String> {
    match slot {
        Some(JsonValue::String(s)) if s.is_empty() => Err(format!("{key} is empty; it must name something")),
        Some(JsonValue::String(s)) => Ok(s),
        Some(_) => Err(format!("{key} is not a string")),
        None => Err(format!("missing key {key:?}")),
    }
}
