use super::local_origin_path;
use std::path::PathBuf;
use wuji_api::{GitRemote, GitRepo};
use wuji_types::GitError;

pub fn local_origin<G: ?Sized + GitRepo + GitRemote>(git: &G, remote: &str) -> Result<Option<PathBuf>, GitError> {
    let urls = git.remote_push_urls(remote)?;
    let Some(url) = urls.first() else { return Ok(None) };
    local_origin_path(url, cfg!(windows), || git.toplevel())
}
