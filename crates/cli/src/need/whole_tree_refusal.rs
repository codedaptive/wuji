//! whole_tree_refusal: `ccwuji need` refuses `.` itself, naming it as the whole tree.
//! whole_tree_refusal_tests covers it; tests/status_need_runs/need.rs (need_dot_is_refused_by_name_as_the_whole_tree)
//! covers the refusal through the ccwuji binary.

use folders::plan::PlanError;

/// The plan refusal for `raw` when it is `.` itself (any trailing '/'s removed), None for every other path.
/// read_need_path asks it before folders' sparse_paths, so the refusal names `.` whether or not sparse_paths
/// keeps a lone ".".
pub fn whole_tree_refusal(raw: &str) -> Option<PlanError> {
    (raw.trim_end_matches('/') == ".").then(|| PlanError {
        reason: "\".\" is the whole tree; need adds one path inside it".to_string(),
    })
}
