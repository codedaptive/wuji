use std::path::PathBuf;

use verbs::report::Report;
use wuji_types::CheckoutRecord;

use crate::upkeep::checkout_line;

pub(crate) fn with_listed_checkouts(mut report: Report, checkouts: &[(PathBuf, CheckoutRecord)]) -> Report {
    report.lines.splice(0..0, checkouts.iter().map(|(path, record)| checkout_line(path, record)));
    report
}
