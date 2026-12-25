use crate::JsonValue;

pub fn object_fields<const N: usize>(
    value: JsonValue,
    keys: [&str; N],
    what: &str,
) -> Result<[Option<JsonValue>; N], String> {
    let JsonValue::Object(pairs) = value else {
        return Err(format!("{what} is not a JSON object"));
    };
    let mut slots: [Option<JsonValue>; N] = std::array::from_fn(|_| None);
    for (name, item) in pairs {
        let Some(slot) = keys.iter().position(|k| *k == name).map(|i| &mut slots[i]) else {
            return Err(format!("{what} has unknown key {name:?}"));
        };
        if slot.replace(item).is_some() {
            return Err(format!("{what} has key {name:?} twice"));
        }
    }
    Ok(slots)
}
