//! One clean path need_paths takes from need_waiting's list, or the reason it is refused.
//! Pure; need_path_tests exercises it.

use crate::plan::{sparse_paths, PlanError};

/// `path` cleaned as sparse_paths cleans it, every refusal (a line break among them) passed through, so need_waiting
/// refuses before it writes anything. Also refuses "." itself, "./" included: it is the whole tree, and need_waiting adds
/// a path inside the tree.
pub(crate) fn need_path(path: &str) -> Result<String, PlanError> {
    let clean = sparse_paths(&[path.to_string()], &[])?.remove(0);
    if clean == "." {
        return Err(PlanError {
            reason: format!("need path {path:?} is \".\", the whole tree: need adds a path inside the tree"),
        });
    }
    Ok(clean)
}
