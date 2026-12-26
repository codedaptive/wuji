use crate::evidence::evidence_refname;
use wuji_types::{is_evidence_name, Oid};

pub(crate) fn incoming_target(new: &Oid, incoming: &str) -> Option<String> {
    let suffix = incoming.strip_prefix(&format!("refs/wuji/incoming/{new}/evidence/"))?;
    let (commit, name) = match suffix.split_once('/') {
        Some((commit, name)) => (Oid::parse(commit).ok()?, name),
        None => (new.clone(), suffix),
    };
    is_evidence_name(name).then(|| evidence_refname(&commit, name))
}
