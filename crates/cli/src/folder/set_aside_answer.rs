//! The answer of a `ccwuji folder` act that set folders aside (remove, remove --drop, keep, drop), once locked_act has
//! answered (SPEC-cli 05 folder remove, keep, drop): the set-aside folders are deleted only with the lock released.

use wuji_types::{SetAside, SetAsideLeft};

use super::with_set_aside_left;
use verbs::report::{ExitCode, Report};

const UNRELEASED: &str = "the lock was not released, so nothing was deleted";

/// `done` is locked_act's answer, `acted` the act's report when the act succeeded (else None) and `set_aside` the
/// folders the act set aside. Ok: `finish` deletes them and with_set_aside_left adds what it could not delete. Err
/// after an act (the release failed): `finish` is not called, since the verb may no longer hold the lock, and
/// with_set_aside_left adds each folder, in order, with the why "the lock was not released, so nothing was deleted",
/// to the act's report joined with the release's when the act was done, or to the act's report alone when it was not
/// (keep's refused move: the work's answer wins). Err with no act (the lock was not taken, recover failed or the act
/// refused): the report as it is. `as_list` is with_set_aside_left's.
pub(crate) fn set_aside_answer(
    done: Result<Report, Report>,
    acted: Option<Report>,
    set_aside: &[SetAside],
    as_list: bool,
    finish: impl FnOnce(&[SetAside]) -> Vec<SetAsideLeft>,
) -> Report {
    match (done, acted) {
        (Ok(report), _) => with_set_aside_left(report, &finish(set_aside), as_list),
        (Err(release), Some(act)) if act.exit == ExitCode::Done => {
            with_set_aside_left(joined(act, release), &unreleased(set_aside), as_list)
        }
        (Err(_), Some(act)) => with_set_aside_left(act, &unreleased(set_aside), as_list),
        (Err(report), None) => report,
    }
}

/// The act's lines and fields, each followed by the release's; verb, exit, outcome, owner and next the release's.
fn joined(act: Report, release: Report) -> Report {
    let mut lines = act.lines;
    lines.extend(release.lines);
    let mut fields = act.fields;
    fields.extend(release.fields);
    Report { lines, fields, ..release }
}

fn unreleased(set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
    set_aside
        .iter()
        .map(|folder| SetAsideLeft { path: folder.path.clone(), why: UNRELEASED.to_string() })
        .collect()
}
