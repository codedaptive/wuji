//! The answer of a `ccwuji folder` act that set folders aside (remove, remove --drop, keep, drop), once locked_act has
//! answered (SPEC-cli 05 folder remove, keep, drop): the set-aside folders are deleted only with the lock released.

use folders::{SetAside, SetAsideLeft};

use super::with_set_aside_left;
use crate::report::Report;

const UNRELEASED: &str = "the lock was not released, so nothing was deleted";

/// `done` is locked_act's answer and `set_aside` the folders the act set aside. Ok: `finish` deletes them and
/// with_set_aside_left adds what it could not delete. Err with folders set aside (the act succeeded, the release
/// failed): `finish` is not called, since the verb may no longer hold the lock, and with_set_aside_left adds each
/// folder, in order, with the why "the lock was not released, so nothing was deleted". Err with none (the lock was
/// not taken, the release failed with none set aside, or the act refused): the report as it is. `as_list` is
/// with_set_aside_left's.
pub(crate) fn set_aside_answer(
    done: Result<Report, Report>,
    set_aside: &[SetAside],
    as_list: bool,
    finish: impl FnOnce(&[SetAside]) -> Vec<SetAsideLeft>,
) -> Report {
    match done {
        Ok(report) => with_set_aside_left(report, &finish(set_aside), as_list),
        Err(report) if !set_aside.is_empty() => with_set_aside_left(report, &unreleased(set_aside), as_list),
        Err(report) => report,
    }
}

fn unreleased(set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
    set_aside
        .iter()
        .map(|folder| SetAsideLeft { path: folder.path.clone(), why: UNRELEASED.to_string() })
        .collect()
}
