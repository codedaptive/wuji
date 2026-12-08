//! A member value of a folder record's JSON object.
//! A bare type; parse_record_json_tests and decode_folder_record_tests exercise it.

/// The only values a record holds: no numbers or booleans, so parse_record_json refuses them. `Object` is a nested
/// object's members in text order with repeats kept, as the record's own members are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecordJsonValue {
    Null,
    String(String),
    Strings(Vec<String>),
    Object(Vec<(String, RecordJsonValue)>),
}
