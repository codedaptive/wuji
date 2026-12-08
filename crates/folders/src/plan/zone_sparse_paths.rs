//! The cone set for a zone folder, which may be empty.

use super::{sparse_paths, PlanError};

/// For a zone folder: both lists empty is the empty list, git's empty cone, which holds the top-level files only
/// (SPEC-folders, "A zone may have no paths"); otherwise exactly sparse_paths' answer, each refusal included.
pub(crate) fn zone_sparse_paths(work_order_paths: &[String], needed_paths: &[String]) -> Result<Vec<String>, PlanError> {
    if work_order_paths.is_empty() && needed_paths.is_empty() {
        return Ok(Vec::new());
    }
    sparse_paths(work_order_paths, needed_paths)
}
