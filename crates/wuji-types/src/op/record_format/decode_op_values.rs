use crate::{object_fields, take_string, JsonValue};

pub fn decode_op_values(value: JsonValue) -> Result<Vec<(String, String)>, String> {
    let JsonValue::Array(items) = value else {
        return Err("values is not an array".to_string());
    };
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| pair(item).map_err(|e| format!("value {}: {e}", i + 1)))
        .collect()
}

fn pair(item: JsonValue) -> Result<(String, String), String> {
    let [name, value] = object_fields(item, ["name", "value"], "the item")?;
    Ok((take_string(name, "name")?, take_string(value, "value")?))
}
