use std::path::{Component, PathBuf};

pub fn named_roots(named: &[PathBuf]) -> Vec<PathBuf> {
    named
        .iter()
        .map(|path| path.components().filter(|part| *part != Component::CurDir).collect())
        .collect()
}
