use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use super::{set_aside_folder, Teardown};
use wuji_types::{FolderError, SetAside};

pub(crate) fn tear_down_folders<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    common: &Path,
    op_id: &str,
    key: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let mut set_aside = Vec::new();
    for folder in folders {
        set_aside.extend(set_aside_folder(git, fs, common, op_id, key, folder)?);
    }
    Ok(set_aside)
}
