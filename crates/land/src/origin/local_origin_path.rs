use std::path::{Path, PathBuf};

pub(crate) fn local_origin_path<E>(
    url: &str,
    top: impl FnOnce() -> Result<PathBuf, E>,
) -> Result<Option<PathBuf>, E> {
    if let Some(path) = url.strip_prefix("file://") {
        return Ok(Some(PathBuf::from(path)));
    }
    if Path::new(url).is_absolute()
        || matches!(url.as_bytes(), [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic())
    {
        return Ok(Some(PathBuf::from(url)));
    }
    if url.is_empty() || url.split('/').next().is_some_and(|first| first.contains(':')) {
        return Ok(None);
    }
    Ok(Some(top()?.join(url)))
}
