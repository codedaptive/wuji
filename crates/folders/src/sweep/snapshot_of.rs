use wuji_types::{Oid, SNAP_REF_PREFIX};

/// The snapshot ref of `refs/heads/req/<zone>/<request>` (leftover_branches' shape) with its id, when `refs`
/// holds it. Two callers: sweep_pick picks the ref with its joined branch, and hold_differing compares a gone
/// folder's snapshot with its branch tip.
pub(crate) fn snapshot_of(branch: &str, refs: &[(Oid, String)]) -> Option<(String, Oid)> {
    let zone_request = branch.strip_prefix("refs/heads/req/")?;
    let name = format!("{SNAP_REF_PREFIX}{zone_request}");
    let (oid, _) = refs.iter().find(|(_, other)| *other == name)?;
    Some((name, oid.clone()))
}
