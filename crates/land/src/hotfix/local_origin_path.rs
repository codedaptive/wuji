use std::path::{Path, PathBuf};

pub(crate) fn local_origin_path(url: &str, top: &Path) -> Option<PathBuf> {
    if let Some(path) = url.strip_prefix("file://") {
        return Some(PathBuf::from(path));
    }
    if matches!(url.as_bytes(), [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic()) {
        return Some(PathBuf::from(url));
    }
    if url.is_empty() || url.split('/').next()?.contains(':') {
        return None;
    }
    Some(top.join(url))
}
