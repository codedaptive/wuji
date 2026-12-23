use wuji_api::{FileSystem, GitRepo};

use super::{read_need_log, NeedLog};
use crate::make::FolderError;

pub fn need_records<G: GitRepo + ?Sized>(git: &G, fs: &dyn FileSystem) -> Result<NeedLog, FolderError> {
    read_need_log(fs, &git.common_dir().map_err(FolderError::Git)?)
}
