//! paused_field: after-publish's JSON member `paused` (SPEC-cli 06).

use super::ZonePauseOutcome;
use crate::report::OutValue;

/// A list, in the order of `pauses`, of one object {zone, folder, commit} for each zone Found already paused or
/// Paused by this run; the other outcomes are left out.
pub fn paused_field(pauses: &[(String, ZonePauseOutcome)]) -> OutValue {
    OutValue::List(
        pauses
            .iter()
            .filter_map(|(zone, pause)| match pause {
                ZonePauseOutcome::Found { folder, commit } | ZonePauseOutcome::Paused { folder, commit } => {
                    Some(OutValue::Object(vec![
                        ("zone".to_string(), OutValue::Text(zone.clone())),
                        ("folder".to_string(), OutValue::Text(folder.display().to_string())),
                        ("commit".to_string(), OutValue::Text(commit.to_string())),
                    ]))
                }
                _ => None,
            })
            .collect(),
    )
}
