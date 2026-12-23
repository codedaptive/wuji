use wuji_api::LockFiles;

pub(super) struct TakeoverGuard<'a>(pub(super) &'a dyn LockFiles, pub(super) &'a str);
