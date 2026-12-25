use wuji_types::SnapshotError;

pub fn attempt_head_next(error: &SnapshotError, attempt_branch: Option<&str>) -> Option<String> {
    match (error, attempt_branch) {
        (SnapshotError::UnbornHead { .. }, Some(branch)) => {
            Some(format!("check out the branch {branch} in the attempt's folder, then repeat the same command"))
        }
        _ => None,
    }
}
