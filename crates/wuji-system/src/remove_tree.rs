use crate::{build_output::is_link, optional::optional, remove_file::remove_file};
use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn remove_tree(path: &Path) -> io::Result<bool> {
    let Some(meta) = optional(fs::symlink_metadata(path))? else {
        return Ok(false);
    };
    if is_link(&meta) || !meta.is_dir() {
        return remove_file(path);
    }
    Ok(optional(fs::remove_dir_all(path))?.is_some())
}
