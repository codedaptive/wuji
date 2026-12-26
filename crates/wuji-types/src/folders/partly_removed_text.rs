use std::path::{Path, PathBuf};

pub(crate) fn partly_removed_text(path: &Path, left: &[PathBuf]) -> String {
    if left.is_empty() {
        return format!(
            "{} was partly removed: git removed its worktree entry, and what it left there could not be listed",
            path.display()
        );
    }
    format!(
        "{} was partly removed: git removed its worktree entry and left {}",
        path.display(),
        left.iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}
