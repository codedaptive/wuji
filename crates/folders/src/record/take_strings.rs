use super::RecordJsonValue;

pub(crate) fn take_strings(slot: Option<RecordJsonValue>, name: &str) -> Result<Vec<String>, String> {
    match slot {
        Some(RecordJsonValue::Strings(items)) => Ok(items),
        Some(_) => Err(format!("{name} is not an array of strings")),
        None => Err(format!("missing key {name:?}")),
    }
}
