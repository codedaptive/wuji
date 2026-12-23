use super::local_origin_path;
use crate::guard::guard_config_path;
use crate::landing::PublishError;
use gitio::Git;
use std::path::PathBuf;

pub(crate) fn guarded_origin(git: &Git, remote: &str) -> Result<Option<PathBuf>, PublishError> {
    let urls = git.remote_push_urls(remote).map_err(PublishError::Git)?;
    let Some(url) = urls.first() else { return Ok(None) };
    let Some(path) = local_origin_path(url, || git.toplevel()).map_err(PublishError::Git)? else {
        return Ok(None);
    };
    let Ok(common) = Git::new(&path).common_dir() else { return Ok(None) };
    Ok(guard_config_path(&common).exists().then_some(path))
}
