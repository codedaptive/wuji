use wuji_types::{EvidenceRule, HotfixRule, JsonValue};

use super::{take_members, take_strings};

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
