use verbs::report::OutValue;
use wuji_types::ListedRecord;

use verbs::context::branch_short_name;

pub(crate) fn record_fields(record: &ListedRecord) -> [(String, OutValue); 2] {
    match record {
        ListedRecord::Folder(record) => [
            ("zone".to_string(), OutValue::Text(record.zone.clone())),
            ("request".to_string(), record.request.clone().map_or(OutValue::Null, OutValue::Text)),
        ],
        ListedRecord::Checkout(record) => [
            ("branch".to_string(), OutValue::Text(branch_short_name(&record.branch).to_string())),
            ("parent".to_string(), OutValue::Text(branch_short_name(&record.parent).to_string())),
        ],
    }
}
