use verbs::report::Report;
use wuji_types::Oid;

use crate::join::not_replayed_part;

pub(crate) fn with_not_replayed(report: Report, not_replayed: &[Oid]) -> Report {
    let (mut lines, field) = not_replayed_part(not_replayed);
    lines.extend(report.lines);
    let fields = report.fields.into_iter().chain(field).collect();
    Report { lines, fields, ..report }
}
