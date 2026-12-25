use std::path::Path;

use wuji_types::CheckoutRecord;

use verbs::context::branch_short_name;

pub(crate) fn checkout_line(path: &Path, record: &CheckoutRecord) -> String {
    format!("{} is a checkout of {} on {}", path.display(), branch_short_name(&record.parent), branch_short_name(&record.branch))
}
