use crate::{take_oid, JsonValue, Oid};

pub fn take_optional_oid(slot: Option<JsonValue>, name: &str) -> Result<Option<Oid>, String> {
    match slot {
        Some(JsonValue::Null) => Ok(None),
        other => take_oid(other, name).map(Some),
    }
}
