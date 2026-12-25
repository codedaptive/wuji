use std::path::Path;

use crate::report::next_word;

pub fn resolve_in_next(folder: &Path) -> String {
    format!("cd {}, then ccwuji resolve --actor <name>", next_word(&folder.display().to_string()))
}
