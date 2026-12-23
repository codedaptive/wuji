use wuji_types::Oid;

use wuji_types::JsonValue;
use super::{object_fields, take_optional_oid, take_string};

pub(crate) fn decode_ref_actual(value: JsonValue) -> Result<(String, Option<Oid>), String> {
    let [refname, actual] = object_fields(value, ["ref", "actual"], "the ref entry")?;
    Ok((take_string(refname, "ref")?, take_optional_oid(actual, "actual")?))
}
