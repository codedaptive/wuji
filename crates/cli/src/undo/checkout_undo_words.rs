use verbs::report::Report;

use crate::checkout_words;

const COORDINATOR: &str = "the zone's coordinator";
const MAKER: &str = "whoever made this checkout";

pub(crate) fn checkout_undo_words(report: Report) -> Report {
    let report = checkout_words(report);
    Report {
        owner: report.owner.map(|owner| owner.replace(COORDINATOR, MAKER)),
        next: report.next.replace(COORDINATOR, MAKER),
        ..report
    }
}
