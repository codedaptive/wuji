use wuji_types::{landing_name, ListedRecord};

use verbs::context::branch_short_name;

pub(crate) fn record_name(record: &ListedRecord) -> String {
    match record {
        ListedRecord::Checkout(record) => branch_short_name(&record.branch).to_string(),
        ListedRecord::Folder(record) => landing_name(&record.zone, record.request.as_deref()),
    }
}
