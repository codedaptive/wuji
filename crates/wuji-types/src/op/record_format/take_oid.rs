use crate::{take_string, JsonValue, Oid};

pub fn take_oid(slot: Option<JsonValue>, name: &str) -> Result<Oid, String> {
    let text = take_string(slot, name)?;
    Oid::parse(&text).map_err(|_| format!("{name} {text:?} is not a git object id"))
}
