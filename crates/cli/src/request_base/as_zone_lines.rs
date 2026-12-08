//! as_zone_lines: the report lines for request partners read as their zone's tip (SPEC-cli 05, `folder request`).

use join::AsZone;

/// One line per entry, in order: `partner <zone>/<request> read as zone <zone>'s tip: <why>`.
pub(crate) fn as_zone_lines(as_zone: &[AsZone]) -> Vec<String> {
    as_zone
        .iter()
        .map(|entry| format!("partner {0}/{1} read as zone {0}'s tip: {2}", entry.zone, entry.request, entry.why))
        .collect()
}
