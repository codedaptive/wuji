use crate::hotfix::HotfixStep;
use std::slice::from_ref;
use wuji_types::Oid;

pub(crate) fn decide_hotfix<E>(
    origin: &Oid,
    hotfix: &Oid,
    parents: &[Oid],
    names: &[String],
    missing: impl FnOnce(&[String]) -> Result<Vec<String>, E>,
) -> Result<HotfixStep, E> {
    if origin == hotfix {
        return Ok(HotfixStep::Repeat);
    }
    if parents != from_ref(origin) {
        return Ok(HotfixStep::NotOnOrigin);
    }
    let lacked = missing(names)?;
    Ok(if lacked.is_empty() { HotfixStep::Publish } else { HotfixStep::EvidenceMissing { names: lacked } })
}
