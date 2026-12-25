use super::Prepared;
use wuji_api::LogOps;
use wuji_types::LockName;
use std::fmt::Debug;

pub fn with_lock<T, E: Debug>(p: &Prepared, work: impl FnOnce() -> Result<T, E>) -> T {
    oplog::Log::new(&p.f.git, oplog_files::Files::at(&p.f.common).store()).with_lock(&LockName::Land, "rit3-lock", work).unwrap()
}
