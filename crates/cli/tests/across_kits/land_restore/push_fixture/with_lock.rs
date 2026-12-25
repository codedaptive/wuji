use super::Prepared;
use wuji_api::LogOps;
use wuji_types::LockName;
use std::fmt::Debug;

pub fn with_lock<T, E: Debug>(p: &Prepared, work: impl FnOnce() -> Result<T, E>) -> T {
    crate::support::with_op_log(&p.f.git, &p.f.common, |log| log.with_lock(&LockName::Land, "rit3-lock", work)).unwrap()
}
