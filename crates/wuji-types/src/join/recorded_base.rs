use crate::BASE_AFTER;
use crate::BASE_BEFORE;
use crate::join::decode_request_base;
use crate::OpBase;
use crate::RequestBase;
use crate::ValuedRecord;

pub fn recorded_base(op: &ValuedRecord) -> OpBase {
    if !matches!(op.record.kind.as_str(), "join-rebase" | "join-zone-request") {
        return OpBase::NotRecorded;
    }
    let (Some(before), Some(after)) = (value(op, BASE_BEFORE), value(op, BASE_AFTER)) else {
        return OpBase::NotRecorded;
    };
    match (decoded(BASE_BEFORE, before), decoded(BASE_AFTER, after)) {
        (Ok(before), Ok(after)) => OpBase::Recorded { before, after },
        (Err(reason), _) | (_, Err(reason)) => OpBase::Unreadable { reason },
    }
}

fn value<'a>(op: &'a ValuedRecord, key: &str) -> Option<&'a str> {
    op.values.iter().find(|(name, _)| name == key).map(|(_, text)| text.as_str())
}

fn decoded(key: &str, text: &str) -> Result<RequestBase, String> {
    decode_request_base(text).map_err(|reason| format!("{key}: {reason}"))
}
