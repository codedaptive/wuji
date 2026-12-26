use wuji_types::ResolvedBase;

use super::left_set_report;
use verbs::report::{OutValue, Report};
use verbs::request_base::recorded_base_of;

use crate::args::partner_label;
use crate::request_base::partners_json;

pub(crate) fn resolve_partners_report(report: Report, resolved: &ResolvedBase) -> Report {
    if !resolved.left_partners.is_empty() {
        return left_set_report(report, &resolved.left_partners);
    }
    if ::join::kept_partner_merge(resolved).is_none() {
        return report;
    }
    let recorded = recorded_base_of(&resolved.base);
    let mut lines = report.lines;
    for partner in &recorded.partners {
        lines.push(format!(
            "partner {} kept: the request stands on the merge {} with it",
            partner_label(&partner.zone, partner.request.as_deref()),
            recorded.base
        ));
    }
    let mut fields = report.fields;
    fields.push(("partners".to_string(), OutValue::Raw(partners_json(&recorded.partners))));
    Report { lines, fields, next: "ccwuji join".to_string(), ..report }
}
