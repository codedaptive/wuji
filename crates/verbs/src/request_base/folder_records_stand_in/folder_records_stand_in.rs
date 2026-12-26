use std::cell::RefCell;
use std::path::PathBuf;

use wuji_types::GitError;

use crate::request_base::StoredRecord;

pub struct FolderRecordsStandIn {
    pub stored: RefCell<StoredRecord>,
    pub rewrite_failure: Option<GitError>,
    pub git_dir: PathBuf,
}
