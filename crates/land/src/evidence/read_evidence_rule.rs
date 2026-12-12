use super::{decode_evidence_rule, EvidenceRule, HotfixRule};
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn read_evidence_rule(common: &Path) -> Result<(Option<EvidenceRule>, Option<HotfixRule>), String> {
    let path = common.join("wuji").join("config.json");
    match std::fs::read_to_string(&path) {
        Ok(text) => decode_evidence_rule(&text)
            .map_err(|reason| format!("{} is not a Wuji config: {reason}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok((None, None)),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}
