use wuji_types::Oid;

use crate::LandRefs;

use super::BisectError;

pub(crate) fn decide_bisect_range(
    refs: &LandRefs,
    tip: &Oid,
    last_pass: &Oid,
    failed: &Oid,
    mut line: impl FnMut(&Oid, &Oid) -> Result<Option<Vec<Oid>>, BisectError>,
) -> Result<Vec<Oid>, BisectError> {
    if line(failed, tip)?.is_none() {
        return Err(BisectError::NotOnOrigin { failed: failed.clone(), origin_branch: refs.origin_branch.clone() });
    }
    line(last_pass, failed)?
        .ok_or_else(|| BisectError::OffTheLine { last_pass: last_pass.clone(), failed: failed.clone() })
}
