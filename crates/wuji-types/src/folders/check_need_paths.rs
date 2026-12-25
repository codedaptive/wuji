use super::{need_path, NeedPathsChecked};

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
