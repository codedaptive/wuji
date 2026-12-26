//! merge_refresh_report: the partner-merge parts of a `ccwuji folder refresh` report: the merge `--with` put the
//! folder on, the partners dropped as already in the zone, and the merge a plain refresh brought it back from.

use wuji_types::{Oid, RecordedBase};

use verbs::report::{OutValue, Report};
use verbs::request_base::partners_line;

use crate::request_base::partners_json;

/// `report` is refresh_report's; its lines after the first are kept after the ones added here, in this order:
/// - `back_from`, given only once the folder is back at the tip and the record's merge removed: "brought back from
///   the partner merge <m> and removed it from the folder's record", and the outcome "refreshed", since the record
///   changed even when the files did not;
/// - `onto`, the merge recorded: partners_line of its partners; the field tip set to `tip`, the zone's tip (the
///   report's tip being the merge), then the fields merge (the merge commit) and partners (partners_json);
/// - `in_zone` not empty: "already in zone <zone>, not merged as partners: <p, q>" and the field partners_in_zone.
pub fn merge_refresh_report(
    mut report: Report,
    zone: &str,
    tip: &Oid,
    onto: Option<&RecordedBase>,
    in_zone: &[String],
    back_from: Option<&Oid>,
) -> Report {
    let mut added = Vec::new();
    if let Some(merge) = back_from {
        added.push(format!("brought back from the partner merge {merge} and removed it from the folder's record"));
        report.outcome = "refreshed".to_string();
    }
    if let Some(merge) = onto {
        added.push(partners_line(&merge.partners));
        for (name, value) in report.fields.iter_mut() {
            if name == "tip" {
                *value = OutValue::Text(tip.to_string());
            }
        }
        report.fields.push(("merge".to_string(), OutValue::Text(merge.base.to_string())));
        report.fields.push(("partners".to_string(), OutValue::Raw(partners_json(&merge.partners))));
    }
    if !in_zone.is_empty() {
        added.push(format!("already in zone {zone}, not merged as partners: {}", in_zone.join(", ")));
        report.fields.push(("partners_in_zone".to_string(), OutValue::Texts(in_zone.to_vec())));
    }
    let at = report.lines.len().min(1);
    report.lines.splice(at..at, added);
    report
}
