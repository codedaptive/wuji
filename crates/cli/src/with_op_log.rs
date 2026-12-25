use std::path::Path;

use gitio::Git;

pub(crate) fn with_op_log<R>(git: &Git, common: &Path, act: impl FnOnce(&oplog::Log<'_, Git>) -> R) -> R {
    let files = oplog_files::Files::at(common);
    let log = oplog::Log::new(git, files.store());
    act(&log)
}
