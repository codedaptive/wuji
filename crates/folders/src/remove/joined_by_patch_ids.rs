use std::collections::HashSet;

use wuji_types::PatchId;

pub(crate) fn joined_by_patch_ids(request: &[Option<PatchId>], zone: &[Option<PatchId>]) -> bool {
    let zone: HashSet<_> = zone.iter().flatten().collect();
    request.iter().any(Option::is_some) && request.iter().flatten().all(|id| zone.contains(id))
}
