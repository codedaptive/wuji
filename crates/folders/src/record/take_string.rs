use super::RecordJsonValue;

pub(crate) fn take_string(slot: Option<RecordJsonValue>, name: &str) -> Result<String, String> {
    match slot {
        Some(RecordJsonValue::String(s)) => Ok(s),
        Some(_) => Err(format!("{name} is not a string")),
        None => Err(format!("missing key {name:?}")),
    }
}
