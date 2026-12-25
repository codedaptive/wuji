use verbs::report::{Report, OWN_NOT_A_FOLDER_NEXT};
use wuji_types::FolderError;

use crate::checkout_words;
use crate::join::move_refusal_report;

const REQUEST_BRANCH: &str = "the request branch";
const CHECKOUT_BRANCH: &str = "the checkout's branch";
const NOT_A_CHECKOUT_NEXT: &str = "make the checkout again with ccwuji folder new";

pub(crate) fn checkout_move_refusal_report(
    verb: &str,
    error: &FolderError,
    before: Vec<String>,
    moved: Option<&str>,
) -> Report {
    let report = checkout_words(move_refusal_report(error, before, moved));
    let own_line = |line: String| match line.strip_prefix(REQUEST_BRANCH) {
        Some(rest) => format!("{CHECKOUT_BRANCH}{rest}"),
        None => line,
    };
    Report {
        verb: verb.to_string(),
        lines: report.lines.into_iter().map(own_line).collect(),
        next: report
            .next
            .replace(OWN_NOT_A_FOLDER_NEXT, NOT_A_CHECKOUT_NEXT)
            .replace(REQUEST_BRANCH, CHECKOUT_BRANCH),
        ..report
    }
}
