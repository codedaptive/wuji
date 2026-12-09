//! with_zone_settled: after-publish's report with each zone's receipt paths settled by its move (SPEC-cli 01,
//! `receipts`).

use std::path::PathBuf;

use crate::report::{OutValue, Report};

/// `report` with the field `settled` pushed: an object keyed by each zone in `zones`, in order, its value the paths
/// as text in their order (empty when none settled). Each zone with any settled path adds the line `settled <n>
/// receipt paths to origin, then each replayed commit, in zone <zone>` after the report's lines, in zone order.
/// Nothing else changes.
pub(crate) fn with_zone_settled(mut report: Report, zones: &[(String, Vec<PathBuf>)]) -> Report {
    report.lines.extend(
        zones
            .iter()
            .filter(|(_, settled)| !settled.is_empty())
            .map(|(zone, settled)| {
                format!("settled {} receipt paths to origin, then each replayed commit, in zone {zone}", settled.len())
            }),
    );
    let members = zones
        .iter()
        .map(|(zone, settled)| {
            (zone.clone(), OutValue::Texts(settled.iter().map(|path| path.display().to_string()).collect()))
        })
        .collect();
    report.fields.push(("settled".to_string(), OutValue::Object(members)));
    report
}
