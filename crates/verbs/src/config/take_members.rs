use wuji_types::JsonValue;

pub(crate) fn take_members<const N: usize>(
    value: JsonValue,
    keys: [&str; N],
    place: &str,
) -> Result<[Option<JsonValue>; N], String> {
    let JsonValue::Object(members) = value else {
        return Err(format!("{place} is not an object"));
    };
    let mut slots: [Option<JsonValue>; N] = std::array::from_fn(|_| None);
    for (name, value) in members {
        let Some(i) = keys.iter().position(|k| *k == name) else {
            return Err(format!("unknown key {name:?} in {place}"));
        };
        if slots[i].replace(value).is_some() {
            return Err(format!("key {name:?} appears twice in {place}"));
        }
    }
    Ok(slots)
}
