//! with_repeat_next: a `ccwuji land --resolution` report whose next repeats the landing with its resolution.
//! land_report's Busy and ZoneInBatch nexts are the plain landing's own, and evidence_refusal_report, which publish
//! also uses, ends its land EvidenceMissing next the same way: each with the plain repeat, `ccwuji land <commit>
//! --actor <name>`. A landing on a resolution repeated plainly would land without it and conflict, so its repeat
//! carries the resolution.

use crate::report::Report;

/// `report` with the suffix `plain` of its next replaced by `repeat`; unchanged when next does not end with `plain`.
pub fn with_repeat_next(mut report: Report, plain: &str, repeat: &str) -> Report {
    if let Some(lead) = report.next.strip_suffix(plain) {
        report.next = format!("{lead}{repeat}");
    }
    report
}
