use verbs::report::{Holder, Report};
use wuji_types::FolderError;

use crate::join::move_refusal_report;

pub(crate) fn checkout_move_refusal_report(
    verb: &str,
    error: &FolderError,
    before: Vec<String>,
    moved: Option<&str>,
) -> Report {
    Report { verb: verb.to_string(), ..move_refusal_report(error, before, moved, Holder::Checkout) }
}
