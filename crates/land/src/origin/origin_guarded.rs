use crate::guard::guard_config_path;
use wuji_api::{FileSystem, GitRepo};

pub fn origin_guarded<G2: ?Sized + GitRepo>(origin_git: &G2, fs: &dyn FileSystem) -> bool {
    let Ok(common) = origin_git.common_dir() else { return false };
    matches!(fs.entry(&guard_config_path(&common)), Ok(Some(_)))
}
