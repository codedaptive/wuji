use wuji_types::ListedRecord;

use verbs::context::branch_short_name;
use verbs::report::partner_label;

pub(crate) fn record_name(record: &ListedRecord) -> String {
    match record {
        ListedRecord::Checkout(record) => branch_short_name(&record.branch).to_string(),
        ListedRecord::Folder(record) => partner_label(&record.zone, record.request.as_deref()),
    }
}
