use std::path::{Path, PathBuf};

use super::restricted_tool::restricted_tool;

pub fn standalone_path(entries: &[PathBuf], executable: impl Fn(&Path, &str) -> bool) -> Vec<PathBuf> {
    entries.iter().filter(|entry| restricted_tool(entry, &executable).is_none()).cloned().collect()
}
