use ::join::{AsZone, PartnerName};
use folders::RequestPartner;

use crate::report::{OutValue, Report};
use crate::request_base::{as_zone_lines, partners_line, partners_json};

pub(crate) fn add_partners_part(
    report: &mut Report,
    zone: &str,
    asked: &[PartnerName],
    recorded: &[RequestPartner],
    as_zone: &[AsZone],
) {
    report.lines.push(partners_line(recorded));
    report.fields.push(("partners".to_string(), OutValue::Raw(partners_json(recorded))));
    if !as_zone.is_empty() {
        report.lines.extend(as_zone_lines(as_zone));
        let entries = as_zone.iter().map(|entry| {
            OutValue::Object(vec![
                ("zone".to_string(), OutValue::Text(entry.zone.clone())),
                ("request".to_string(), OutValue::Text(entry.request.clone())),
                ("why".to_string(), OutValue::Text(entry.why.clone())),
            ])
        });
        report.fields.push(("as_zone".to_string(), OutValue::List(entries.collect())));
    }
    let in_zone: Vec<String> = asked
        .iter()
        .filter(|name| !recorded.iter().any(|kept| kept.zone == name.zone))
        .filter(|name| {
            !as_zone.iter().any(|entry| {
                name.zone == entry.zone && name.request.as_deref() == Some(entry.request.as_str())
            })
        })
        .map(|name| match &name.request {
            Some(request) => format!("{}/{request}", name.zone),
            None => name.zone.clone(),
        })
        .collect();
    if !in_zone.is_empty() {
        report.lines.push(format!("already in zone {zone}, not recorded as partners: {}", in_zone.join(", ")));
        report.fields.push(("partners_in_zone".to_string(), OutValue::Texts(in_zone)));
    }
}
