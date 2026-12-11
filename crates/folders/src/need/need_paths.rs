//! The clean paths need_waiting adds, from the list it was given, or the reason the list is refused.
//! Pure; need_paths_tests exercises it.

use super::need_path;
use crate::plan::PlanError;

/// Each of `paths` cleaned through need_path, in the order given, the first refusal returned as it is (it names
/// the path). A path that cleans to one already taken counts once, at its first place. An empty list is refused:
/// need adds at least one path.
pub(crate) fn need_paths(paths: &[String]) -> Result<Vec<String>, PlanError> {
    if paths.is_empty() {
        return Err(PlanError { reason: "need was given no path".to_string() });
    }
    let mut clean: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        let one = need_path(path)?;
        if !clean.contains(&one) {
            clean.push(one);
        }
    }
    Ok(clean)
}
