use super::RecordJsonValue;

pub(crate) fn record_fields<const N: usize>(
    members: Vec<(String, RecordJsonValue)>,
    keys: &[&str; N],
) -> Result<[Option<RecordJsonValue>; N], String> {
    let mut slots: [Option<RecordJsonValue>; N] = std::array::from_fn(|_| None);
    for (name, value) in members {
        let Some(i) = keys.iter().position(|k| *k == name) else {
            return Err(format!("unknown key {name:?}"));
        };
        if slots[i].replace(value).is_some() {
            return Err(format!("key {name:?} appears twice"));
        }
    }
    Ok(slots)
}
