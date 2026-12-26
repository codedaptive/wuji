use std::path::{Path, PathBuf};
use std::time::Duration;

use wuji_api::FileSystem;
use wuji_types::{GitError, Version};

use verbs::context::{ContextError, FolderContext};
use verbs::report::Report;

type Moved = Result<Vec<PathBuf>, Report>;

pub(crate) struct ShellIo<'a> {
    pub read_version: &'a dyn Fn() -> Result<Version, GitError>,
    pub move_old_state: &'a dyn Fn(&str, &Path) -> Moved,
    pub read_folder: &'a dyn Fn(&Path) -> Result<FolderContext, ContextError>,
    pub read_common: &'a dyn Fn(&Path) -> Result<PathBuf, GitError>,
    pub fs: &'a dyn FileSystem,
    pub folders_wait: Duration,
}
