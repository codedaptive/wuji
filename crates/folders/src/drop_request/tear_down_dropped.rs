use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use wuji_types::{FolderError, SetAside};
use crate::teardown::{set_aside_unchecked, Teardown};

pub(crate) fn tear_down_dropped<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    common: &Path,
    op_id: &str,
    key: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let mut set_aside = Vec::new();
    for folder in folders {
        set_aside.extend(set_aside_unchecked(git, fs, common, op_id, key, folder)?);
    }
    Ok(set_aside)
}
