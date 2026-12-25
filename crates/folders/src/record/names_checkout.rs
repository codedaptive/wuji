use super::{parse_record_json, RecordJsonValue};

pub(crate) fn names_checkout(text: &str) -> bool {
    parse_record_json(text).is_ok_and(|members| {
        members
            .iter()
            .any(|(name, value)| name == "kind" && matches!(value, RecordJsonValue::String(kind) if kind == "checkout"))
    })
}
