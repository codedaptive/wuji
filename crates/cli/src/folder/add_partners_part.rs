//! add_partners_part: what `ccwuji folder request ... --with` adds to folder_made_report's report: the partners the
//! record holds, the request partners read as their zone's tip, and the partners the zone already held.

use ::join::AsZone;
use crate::args::CutPartner;
use folders::RequestPartner;

use crate::report::{OutValue, Report};
use crate::request_base::{as_zone_lines, partners_line, partners_json};

/// Adds to `report`, after its lines and fields: partners_line's line for `recorded` and a field partners
/// (partners_json's objects); then, when any request partner was read as its zone's tip, as_zone_lines' lines and a
/// field as_zone ({zone, request, why} each); then, when any `asked` partner's zone is not among `recorded` (join's
/// merge drops a partner `zone` already holds), the line "already in zone <zone>, not recorded as partners: <p, q>"
/// and a field partners_in_zone, each named as given (zone, request or pin), in the order asked.
pub(crate) fn add_partners_part(
    report: &mut Report,
    zone: &str,
    asked: &[CutPartner],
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
        .filter(|asked| !recorded.iter().any(|kept| kept.zone == asked.name.zone))
        .map(|asked| match (&asked.name.request, &asked.pin) {
            (Some(request), _) => format!("{}/{request}", asked.name.zone),
            (_, Some(commit)) => format!("{}@{commit}", asked.name.zone),
            _ => asked.name.zone.clone(),
        })
        .collect();
    if !in_zone.is_empty() {
        report.lines.push(format!("already in zone {zone}, not recorded as partners: {}", in_zone.join(", ")));
        report.fields.push(("partners_in_zone".to_string(), OutValue::Texts(in_zone)));
    }
}
