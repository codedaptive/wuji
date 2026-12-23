use crate::valid_path::valid_path;
use wuji_types::GitError;

pub(crate) fn check_paths(paths: &[String]) -> Result<(), GitError> {
    match paths.iter().find(|path| !valid_path(path)) {
        Some(path) => Err(GitError::refusal(vec![], format!("invalid path: {path}"))),
        None => Ok(()),
    }
}
