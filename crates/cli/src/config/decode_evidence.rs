//! The config's `evidence` member.

use land::{EvidenceRule, HotfixRule};
use wuji_types::JsonValue;

use super::{take_members, take_strings};

/// Absent is (None, None): no rule is set. Otherwise `{"land": [strings], "publish": [strings]}`, both keys required,
/// with an optional `"hotfix": [strings]` (SPEC-land 11): absent, no hotfix rule; a list, that HotfixRule, empty
/// included. Anything else is refused naming evidence.
pub(crate) fn decode_evidence(
    slot: Option<JsonValue>,
) -> Result<(Option<EvidenceRule>, Option<HotfixRule>), String> {
    let Some(value) = slot else {
        return Ok((None, None));
    };
    let [land, publish, hotfix] = take_members(value, ["land", "publish", "hotfix"], "evidence")?;
    let rule = EvidenceRule {
        land: take_strings(land, "evidence.land")?,
        publish: take_strings(publish, "evidence.publish")?,
    };
    let hotfix = match hotfix {
        None => None,
        slot => Some(HotfixRule { names: take_strings(slot, "evidence.hotfix")? }),
    };
    Ok((Some(rule), hotfix))
}
