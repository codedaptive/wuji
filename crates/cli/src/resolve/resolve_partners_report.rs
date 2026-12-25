use ::join::ResolvedBase;

use super::left_set_report;
use crate::report::{OutValue, Report};
use crate::request_base::{partners_json, recorded_base_of};

pub(crate) fn resolve_partners_report(report: Report, resolved: &ResolvedBase) -> Report {
    if !resolved.left_partners.is_empty() {
        return left_set_report(report, &resolved.left_partners);
    }
    if resolved.base.partners.is_empty() {
        return report;
    }
    let recorded = recorded_base_of(&resolved.base);
    let onto_merge = format!(", replayed onto a new merge {} of the zone with its partners;", recorded.base);
    let mut lines: Vec<String> =
        report.lines.iter().map(|line| line.replacen(", replayed onto the zone;", &onto_merge, 1)).collect();
    for partner in &recorded.partners {
        let label = match &partner.request {
            Some(request) => format!("{}/{request}", partner.zone),
            None => partner.zone.clone(),
        };
        lines.push(format!("partner {label} kept: the request stands on the merge {} with it", recorded.base));
    }
    let mut fields = report.fields;
    fields.push(("partners".to_string(), OutValue::Raw(partners_json(&recorded.partners))));
    Report { lines, fields, next: "ccwuji join".to_string(), ..report }
}
