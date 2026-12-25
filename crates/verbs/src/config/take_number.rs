use wuji_types::JsonValue;

pub(crate) fn take_number(slot: Option<JsonValue>, key: &str) -> Result<u64, String> {
    match slot {
        Some(JsonValue::Number(n)) => Ok(n),
        Some(_) => Err(format!("{key} is not a number")),
        None => Err(format!("missing key {key:?}")),
    }
}
