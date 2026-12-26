use verbs::report::Report;
use wuji_types::{FolderError, ListedRecord};

use super::not_removed_report;
use verbs::folder::CHECKOUT_JOINED_NEXT;
use verbs::context::branch_short_name;

pub(crate) fn removal_refused_report(record: &ListedRecord, error: &FolderError) -> Report {
    let report = not_removed_report("remove", error);
    let ListedRecord::Checkout(checkout) = record else {
        return report;
    };
    let next = match error {
        FolderError::NotJoined { .. } | FolderError::NotOnParent { .. } => CHECKOUT_JOINED_NEXT.to_string(),
        FolderError::NotAFolder { .. } => format!("put its HEAD back on {}, then repeat", branch_short_name(&checkout.branch)),
        _ => return report,
    };
    Report { owner: Some("this checkout".to_string()), next, ..report }
}
