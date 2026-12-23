use std::path::Path;
use wuji_types::GitError;

pub(crate) fn io_refusal(path: &Path) -> impl FnOnce(std::io::Error) -> GitError + '_ {
    move |error| GitError::refusal(vec![], format!("{}: {error}", path.display()))
}
