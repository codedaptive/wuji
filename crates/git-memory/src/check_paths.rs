use wuji_types::GitError;

pub(crate) fn check_paths(paths: &[String]) -> Result<(), GitError> {
    for path in paths {
        if path.is_empty() || path.starts_with('-') || path.contains(['\n', '\r', '\0']) {
            return Err(GitError::refusal(vec![], format!("not a usable path: {path:?}")));
        }
    }
    Ok(())
}
