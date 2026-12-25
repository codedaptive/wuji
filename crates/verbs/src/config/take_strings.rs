use wuji_types::JsonValue;

pub(crate) fn take_strings(slot: Option<JsonValue>, key: &str) -> Result<Vec<String>, String> {
    let items = match slot {
        Some(JsonValue::Array(items)) => items,
        Some(_) => return Err(format!("{key} is not an array of strings")),
        None => return Err(format!("missing key {key:?}")),
    };
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| match item {
            JsonValue::String(s) => Ok(s),
            _ => Err(format!("{key} item {i} is not a string")),
        })
        .collect()
}
