use wuji_types::JsonValue;

use super::take_name;

pub(crate) fn take_name_optional(slot: Option<JsonValue>, key: &str) -> Result<Option<String>, String> {
    slot.map(|value| take_name(Some(value), key)).transpose()
}
