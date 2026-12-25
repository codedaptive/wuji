use wuji_types::ListedRecord;

use verbs::context::branch_short_name;

pub(crate) fn record_name(record: &ListedRecord) -> String {
    match record {
        ListedRecord::Checkout(record) => branch_short_name(&record.branch).to_string(),
        ListedRecord::Folder(record) => match &record.request {
            Some(request) => format!("{}/{request}", record.zone),
            None => record.zone.clone(),
        },
    }
}
