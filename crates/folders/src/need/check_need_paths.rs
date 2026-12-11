//! Every path of a need list checked: the clean paths need would add, and each refused path with its reason.
//! Pure; check_need_paths_tests exercises it.

use super::{need_path, NeedPathsChecked};

/// Each of `paths` cleaned through need_path, in the order given. A path that cleans to one already clean counts
/// once, at its first place; a refused path is listed once, as given, with its reason. An empty list gives both
/// lists empty.
pub fn check_need_paths(paths: &[String]) -> NeedPathsChecked {
    let mut checked = NeedPathsChecked { clean: Vec::new(), refused: Vec::new() };
    for path in paths {
        match need_path(path) {
            Ok(clean) => {
                if !checked.clean.contains(&clean) {
                    checked.clean.push(clean);
                }
            }
            Err(err) => {
                if !checked.refused.iter().any(|(given, _)| given == path) {
                    checked.refused.push((path.clone(), err));
                }
            }
        }
    }
    checked
}
