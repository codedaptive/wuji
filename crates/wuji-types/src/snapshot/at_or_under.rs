use std::path::{Path, PathBuf};

pub fn at_or_under(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path.starts_with(root))
}
