use crate::{SnapshotError, SnapshotTarget};

pub fn snapshot_ref_name(target: &SnapshotTarget) -> Result<String, SnapshotError> {
    for (field, text) in [("zone", &target.zone), ("request", &target.request)] {
        if text.is_empty() || text.contains('/') {
            return Err(SnapshotError::BadTarget {
                reason: format!("{field} {text:?} is empty or holds '/'"),
            });
        }
    }
    Ok(match target.attempt {
        None => format!("refs/wuji/snap/{}/{}", target.zone, target.request),
        Some(0) => return Err(SnapshotError::BadTarget { reason: "attempt 0 is not 1 or more".to_string() }),
        Some(k) => format!("refs/wuji/trysnap/{}/{}/{k}", target.zone, target.request),
    })
}
