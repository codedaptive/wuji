use std::path::Path;

use wuji_api::OplogStore;

pub fn with_store<R>(common: &Path, act: impl FnOnce(OplogStore<'_>) -> R) -> R {
    act(oplog_files::Files::at(common).store())
}
