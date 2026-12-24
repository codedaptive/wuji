use crate::evidence::is_evidence_name;
use wuji_types::Oid;

pub(crate) fn incoming_target(new: &Oid, incoming: &str) -> Option<String> {
    let suffix = incoming.strip_prefix(&format!("refs/wuji/incoming/{new}/evidence/"))?;
    let (commit, name) = match suffix.split_once('/') {
        Some((commit, name)) => (Oid::parse(commit).ok()?, name),
        None => (new.clone(), suffix),
    };
    is_evidence_name(name).then(|| format!("refs/wuji/evidence/{commit}/{name}"))
}
