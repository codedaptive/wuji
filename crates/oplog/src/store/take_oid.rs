use wuji_types::Oid;

use super::{take_string, JsonValue};

pub(crate) fn take_oid(slot: Option<JsonValue>, name: &str) -> Result<Oid, String> {
    let text = take_string(slot, name)?;
    Oid::parse(&text).map_err(|_| format!("{name} {text:?} is not a git object id"))
}
