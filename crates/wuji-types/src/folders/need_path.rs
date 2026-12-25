use super::{sparse_paths, PlanError};

pub(crate) fn need_path(path: &str) -> Result<String, PlanError> {
    let clean = sparse_paths(&[path.to_string()], &[])?.remove(0);
    if clean == "." {
        return Err(PlanError {
            reason: format!("need path {path:?} is \".\", the whole tree: need adds a path inside the tree"),
        });
    }
    Ok(clean)
}
