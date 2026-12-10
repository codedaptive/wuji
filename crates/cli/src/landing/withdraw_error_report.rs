//! The report of a landing verb that land's withdraw refused, in the cli's own words: land's, gitio's and oplog's
//! Display texts are never printed; only the error's zone, commits, change ID, op id and key are, and through
//! oplog_failure_report, for the Oplog arm's git failure the GitError's args, exit code and first stderr line, and
//! for a protected ref its refname, oids and protector.
//! An op log lock error is lock_report's report, which prints oplog's own text only for a lock error it has no
//! words for (any other lock error).

use land::{SquashError, WithdrawError};

use super::{landing_refusal, landing_state_error_report, oplog_failure_report, squash_error_report};
use crate::report::{failure_report, next_word, Report};

/// - Squash: as squash_error_report words it (from reading the origin tip or the squash ref).
/// - Git: failure_report (exit 5) naming what failed. State: as landing_state_error_report words it.
/// - Oplog: oplog_failure_report; a held op log lock is busy (exit 4, lock_report) naming its holder, a git
///   failure is exit 5 naming git's args, exit code and first stderr line, a protected ref is refused (exit 3)
///   naming the ref and its protector, any other is exit 5.
/// - Published: refused, the squash is in origin; nothing was moved; the next step is new work and a new squash.
/// - Landing: refused, the squash is the landing in flight; nothing was moved; the next step is back-out, then
///   withdraw again.
/// - OpFailed, OpRepeated: as squash_error_report words them.
///
/// The zone goes into Published's and Landing's commands as a fill-in word (report::next_word: one shell word in
/// plain, raw in --json); in their lines and prose it stays raw.
///
/// Every refusal is exit 3, outcome "refused", with no fields.
pub fn withdraw_error_report(verb: &str, error: &WithdrawError) -> Report {
    let nothing_moved = |line: String| vec![line, "nothing was moved".to_string()];
    match error {
        WithdrawError::Squash(error) => squash_error_report(verb, error),
        WithdrawError::Git(_) => failure_report(
            verb,
            "git failed while reading the repository's common dir or building the op that deletes the squash ref",
        ),
        WithdrawError::Oplog(error) => oplog_failure_report(verb, error),
        WithdrawError::State(error) => landing_state_error_report(verb, error),
        WithdrawError::Published { zone, commit, origin } => landing_refusal(
            verb,
            nothing_moved(format!(
                "squash {commit} of zone {zone} is already in origin (at {origin}): it was published and cannot be \
                 withdrawn"
            )),
            "the squash ref",
            format!(
                "commit new work on zone {zone}, then ccwuji squash {} --actor <name> starts a new change",
                next_word(zone)
            ),
        ),
        WithdrawError::Landing { zone, commit, change_id } => landing_refusal(
            verb,
            nothing_moved(format!(
                "squash {commit} of zone {zone} is the landing in flight (change {change_id}), so it cannot be \
                 withdrawn"
            )),
            "the landing in flight",
            format!("ccwuji back-out --actor <name>, then ccwuji withdraw {} --actor <name>", next_word(zone)),
        ),
        WithdrawError::OpFailed(record) => squash_error_report(verb, &SquashError::OpFailed(record.clone())),
        WithdrawError::OpRepeated(record) => squash_error_report(verb, &SquashError::OpRepeated(record.clone())),
    }
}
