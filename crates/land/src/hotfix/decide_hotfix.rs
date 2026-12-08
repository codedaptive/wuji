//! decide_hotfix: publish_hotfix_checked's read decisions (SPEC-land 11, "Read"). decide_hotfix_tests covers every
//! branch.

use crate::hotfix::HotfixStep;
use gitio::Oid;
use std::slice::from_ref;

/// In order: `origin` at `hotfix`, Repeat; `parents` not exactly [`origin`], NotOnOrigin; no hotfix rule items
/// (`names` None), NoRule; `missing` asked for the items the hotfix does not hold among `names` (it reads the hotfix's
/// evidence, so it runs only here) answering any, EvidenceMissing with them; else Publish. An error from `missing`
/// is returned as it is.
pub(crate) fn decide_hotfix<E>(
    origin: &Oid,
    hotfix: &Oid,
    parents: &[Oid],
    names: Option<&[String]>,
    missing: impl FnOnce(&[String]) -> Result<Vec<String>, E>,
) -> Result<HotfixStep, E> {
    if origin == hotfix {
        return Ok(HotfixStep::Repeat);
    }
    if parents != from_ref(origin) {
        return Ok(HotfixStep::NotOnOrigin);
    }
    let Some(names) = names else {
        return Ok(HotfixStep::NoRule);
    };
    let lacked = missing(names)?;
    Ok(if lacked.is_empty() { HotfixStep::Publish } else { HotfixStep::EvidenceMissing { names: lacked } })
}
