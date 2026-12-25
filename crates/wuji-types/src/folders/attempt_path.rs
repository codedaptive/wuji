use std::path::{Path, PathBuf};

pub fn attempt_path(dir: &Path, k: u32) -> PathBuf {
    dir.join(format!("try-{k}"))
}
