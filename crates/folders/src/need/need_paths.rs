//! The clean paths need_waiting adds, from the list it was given, or the reason the list is refused.
//! Pure; need_paths_tests exercises it.

use super::check_need_paths;
use crate::plan::PlanError;

/// The clean paths check_need_paths finds in `paths` (in the order given, a path that cleans to one already taken
/// counted once, at its first place), or its first refusal as it is (it names the path). An empty list is
/// refused: need adds at least one path.
pub(crate) fn need_paths(paths: &[String]) -> Result<Vec<String>, PlanError> {
    if paths.is_empty() {
        return Err(PlanError { reason: "need was given no path".to_string() });
    }
    let checked = check_need_paths(paths);
    match checked.refused.into_iter().next() {
        Some((_, err)) => Err(err),
        None => Ok(checked.clean),
    }
}
