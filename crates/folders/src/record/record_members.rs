use super::{parse_record_json, JsonError, RecordJsonValue};

pub(crate) fn record_members(text: &str) -> Result<Vec<(String, RecordJsonValue)>, String> {
    parse_record_json(text).map_err(|e| match e {
        JsonError::EndOfInput => "the text ends before the record is complete".to_string(),
        JsonError::Invalid(reason) => reason,
    })
}
