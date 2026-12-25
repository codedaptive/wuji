//! record_value: one evidence record as a --json object, for `ccwuji evidence add`'s `record` field.

use wuji_types::EvidenceRecord;

use verbs::report::OutValue;

/// The members name, commit, tree, actor, time and detail as strings, then file: an object of the attached file's
/// name and size, or null. The object of `evidence add`'s `record` and of each of `evidence list`'s `records`.
pub fn record_value(record: &EvidenceRecord) -> OutValue {
    let text = |value: &str| OutValue::Text(value.to_string());
    OutValue::Object(vec![
        ("name".to_string(), text(&record.name)),
        ("commit".to_string(), text(record.commit.as_str())),
        ("tree".to_string(), text(record.tree.as_str())),
        ("actor".to_string(), text(&record.actor)),
        ("time".to_string(), text(&record.time)),
        ("detail".to_string(), text(&record.detail)),
        (
            "file".to_string(),
            record.file.as_ref().map_or(OutValue::Null, |file| {
                OutValue::Object(vec![
                    ("name".to_string(), text(&file.name)),
                    ("size".to_string(), OutValue::Number(file.size)),
                ])
            }),
        ),
    ])
}
