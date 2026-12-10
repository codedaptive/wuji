//! encode_set_aside_record: a set-aside file's text (SPEC-folders WO-folders-8 "Set aside").
//! Pure; encode_set_aside_record_tests covers it.

use super::SetAsideRecord;

/// Four lines, each ending in a line break: `op_id <id>`, `key <key>`, `folder <path>`, `set_aside <path>`. None
/// when a value holds a line break or a path is not UTF-8, since the text could not be read back as written; the
/// caller then removes the folder in place.
pub(crate) fn encode_set_aside_record(record: &SetAsideRecord) -> Option<String> {
    let values = [
        ("op_id", record.op_id.as_str()),
        ("key", record.key.as_str()),
        ("folder", record.folder.to_str()?),
        ("set_aside", record.set_aside.to_str()?),
    ];
    if values.iter().any(|(_, value)| value.contains(['\n', '\r'])) {
        return None;
    }
    Some(values.iter().map(|(field, value)| format!("{field} {value}\n")).collect())
}
