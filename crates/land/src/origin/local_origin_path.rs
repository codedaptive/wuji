use std::path::PathBuf;
use wuji_types::git_reads_absolute;

pub(crate) fn local_origin_path<E>(
    url: &str,
    windows: bool,
    top: impl FnOnce() -> Result<PathBuf, E>,
) -> Result<Option<PathBuf>, E> {
    if let Some(path) = url.strip_prefix("file://") {
        return Ok(Some(PathBuf::from(path)));
    }
    let drive = git_reads_absolute(url, true) && !url.starts_with(['/', '\\']);
    if git_reads_absolute(url, windows) || drive {
        return Ok(Some(PathBuf::from(url)));
    }
    if url.is_empty() || url.split('/').next().is_some_and(|first| first.contains(':')) {
        return Ok(None);
    }
    Ok(Some(top()?.join(url)))
}
