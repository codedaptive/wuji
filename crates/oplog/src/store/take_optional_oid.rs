use wuji_types::Oid;

use wuji_types::JsonValue;
use super::take_oid;

pub(crate) fn take_optional_oid(slot: Option<JsonValue>, name: &str) -> Result<Option<Oid>, String> {
    match slot {
        Some(JsonValue::Null) => Ok(None),
        other => take_oid(other, name).map(Some),
    }
}
