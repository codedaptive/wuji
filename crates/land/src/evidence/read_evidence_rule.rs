use super::decode_evidence_rule;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{EvidenceRule, HotfixRule};

pub(crate) fn read_evidence_rule(
    fs: &dyn FileSystem,
    common: &Path,
) -> Result<(Option<EvidenceRule>, Option<HotfixRule>), String> {
    let path = common.join("wuji").join("config.json");
    let bytes = match fs.read(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok((None, None)),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| format!("cannot read {}: stream did not contain valid UTF-8", path.display()))?;
    decode_evidence_rule(&text).map_err(|reason| format!("{} is not a Wuji config: {reason}", path.display()))
}
