use std::path::Path;

use gitio::Git;

use super::with_store;

pub fn with_op_log<R>(git: &Git, common: &Path, act: impl FnOnce(&oplog::Log<'_, Git>) -> R) -> R {
    with_store(common, |store| act(&oplog::Log::new(git, store)))
}
