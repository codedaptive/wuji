//! decode_set_aside_record: a set-aside file's text read back (SPEC-folders WO-folders-8 "Set aside").
//! Pure; decode_set_aside_record_tests covers it.

use std::path::PathBuf;

use super::SetAsideRecord;

/// The record in `text`, which must be exactly encode_set_aside_record's four lines in order (`op_id `, `key `,
/// `folder `, `set_aside `, each prefix exact), the last ending in a line break. Anything else is refused with what
/// is wrong, since sweep_set_aside deletes the path the record names.
pub(crate) fn decode_set_aside_record(text: &str) -> Result<SetAsideRecord, String> {
    let Some(body) = text.strip_suffix('\n') else {
        return Err("the record does not end with a line break".to_string());
    };
    let lines: Vec<&str> = body.split('\n').collect();
    let Ok([op_id, key, folder, set_aside]) = <[&str; 4]>::try_from(lines.as_slice()) else {
        return Err(format!("the record has {} lines, not 4", lines.len()));
    };
    Ok(SetAsideRecord {
        op_id: value(1, op_id, "op_id")?.to_string(),
        key: value(2, key, "key")?.to_string(),
        folder: PathBuf::from(value(3, folder, "folder")?),
        set_aside: PathBuf::from(value(4, set_aside, "set_aside")?),
    })
}

/// Line `number`'s value after `<field> `, or what is wrong with it.
fn value<'a>(number: usize, line: &'a str, field: &str) -> Result<&'a str, String> {
    line.strip_prefix(field)
        .and_then(|rest| rest.strip_prefix(' '))
        .ok_or_else(|| format!("line {number} does not start with `{field} `"))
}
