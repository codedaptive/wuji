use std::path::{Path, PathBuf};

pub fn resolve_chain(chain: &str, top: &Path) -> PathBuf {
    let path = Path::new(chain);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        top.join(path)
    }
}
