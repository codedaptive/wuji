use crate::{SnapshotError, SnapshotTarget};

pub fn snapshot_ref_name(target: &SnapshotTarget) -> Result<String, SnapshotError> {
    match target {
        SnapshotTarget::Request { zone, request, attempt, .. } => request_ref_name(zone, request, *attempt),
        SnapshotTarget::Checkout { branch, .. } => checkout_ref_name(branch),
    }
}

fn request_ref_name(zone: &str, request: &str, attempt: Option<u32>) -> Result<String, SnapshotError> {
    for (field, text) in [("zone", zone), ("request", request)] {
        if text.is_empty() || text.contains('/') {
            return Err(SnapshotError::BadTarget {
                reason: format!("{field} {text:?} is empty or holds '/'"),
            });
        }
    }
    Ok(match attempt {
        None => format!("refs/wuji/snap/{zone}/{request}"),
        Some(0) => return Err(SnapshotError::BadTarget { reason: "attempt 0 is not 1 or more".to_string() }),
        Some(k) => format!("refs/wuji/trysnap/{zone}/{request}/{k}"),
    })
}

fn checkout_ref_name(branch: &str) -> Result<String, SnapshotError> {
    match branch.strip_prefix("refs/heads/") {
        None => Err(SnapshotError::BadTarget { reason: format!("branch {branch:?} is not under refs/heads/") }),
        Some("") => Err(SnapshotError::BadTarget { reason: format!("branch {branch:?} has no name after refs/heads/") }),
        Some(name) => Ok(format!("refs/wuji/checkout-snap/{name}")),
    }
}
