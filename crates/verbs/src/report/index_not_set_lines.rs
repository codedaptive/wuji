use wuji_types::SnapshotError;

pub fn index_not_set_lines(error: &SnapshotError) -> Vec<String> {
    match error {
        SnapshotError::IndexNotSet { commit, .. } => {
            vec![format!("the branch stands at commit {commit}; the snapshot ref may have moved")]
        }
        _ => Vec::new(),
    }
}
