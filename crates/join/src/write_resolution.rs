use wuji_api::FileSystem;
use crate::resolution::encode_resolution::encode_resolution;
use crate::resolution::resolution_path::resolution_path;
use wuji_types::{JoinRunError, Oid};
use std::path::Path;

pub(crate) fn write_resolution(
    fs: &dyn FileSystem,
    common_dir: &Path,
    name: &str,
    blob: &Oid,
) -> Result<(), JoinRunError> {
    let path = resolution_path(common_dir, name);
    fs.write_whole(&path, encode_resolution(blob).as_bytes())
        .map_err(|source| JoinRunError::StateWrite { path, source })
}
