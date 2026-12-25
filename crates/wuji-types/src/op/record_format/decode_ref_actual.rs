use crate::{object_fields, take_optional_oid, take_string, JsonValue, Oid};

pub fn decode_ref_actual(value: JsonValue) -> Result<(String, Option<Oid>), String> {
    let [refname, actual] = object_fields(value, ["ref", "actual"], "the ref entry")?;
    Ok((take_string(refname, "ref")?, take_optional_oid(actual, "actual")?))
}
