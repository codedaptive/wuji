use verbs::report::{partner_label, with_moved_first, ExitCode, OutValue, Report};
use verbs::request_base::recorded_base_of;
use wuji_types::RequestBase;

use crate::request_base::partners_json;

pub(crate) fn nothing_to_join_report(zone: &str, request: &str, base: &RequestBase, moved: Option<&str>) -> Report {
    let beyond = if base.partners.is_empty() {
        format!("zone {zone} at {}", base.base.short_id())
    } else {
        format!(
            "its partners {}",
            base.partners
                .iter()
                .map(|partner| partner_label(&partner.zone, partner.request.as_deref()))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let label = partner_label(zone, Some(request));
    let lines = vec![
        format!("{label} changes nothing beyond {beyond}"),
        "nothing was joined; its commits and snapshots are kept".to_string(),
    ];
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "nothing-to-join".to_string(),
        lines: with_moved_first(moved, lines),
        owner: Some(label),
        next: "check that the folder's own work is saved (ccwuji status), then ccwuji join".to_string(),
        fields: vec![(
            "base".to_string(),
            OutValue::Object(vec![
                ("commit".to_string(), OutValue::Text(base.base.to_string())),
                ("partners".to_string(), OutValue::Raw(partners_json(&recorded_base_of(base).partners))),
            ]),
        )],
    }
}
