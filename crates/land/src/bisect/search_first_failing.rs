use wuji_types::Oid;

use super::{BisectNotFound, BisectVerdict};

pub(crate) fn search_first_failing<E>(
    last_pass: &Oid,
    candidates: &[Oid],
    mut passes: impl FnMut(&Oid) -> Result<bool, E>,
) -> Result<BisectVerdict, E> {
    let Some(failed) = candidates.last() else {
        return Ok(BisectVerdict::NotFound(match passes(last_pass)? {
            true => BisectNotFound::FailedPasses,
            false => BisectNotFound::LastPassFails,
        }));
    };
    if passes(failed)? {
        return Ok(BisectVerdict::NotFound(BisectNotFound::FailedPasses));
    }
    if !passes(last_pass)? {
        return Ok(BisectVerdict::NotFound(BisectNotFound::LastPassFails));
    }
    let (mut lo, mut hi) = (0, candidates.len());
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if passes(&candidates[mid - 1])? {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(BisectVerdict::FirstFailing(candidates[hi - 1].clone()))
}
