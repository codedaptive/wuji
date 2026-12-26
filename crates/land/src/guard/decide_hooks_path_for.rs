use std::path::PathBuf;

use wuji_types::{git_reads_absolute, HooksPathError};

pub(crate) fn decide_hooks_path_for(value: Option<&str>, windows: bool) -> Result<(), HooksPathError> {
    let Some(value) = value else { return Ok(()) };
    if git_reads_absolute(value, windows) || value.starts_with('~') || value.starts_with("%(prefix)/") {
        return Ok(());
    }
    Err(HooksPathError::Relative { value: PathBuf::from(value) })
}
