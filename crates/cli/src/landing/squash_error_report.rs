//! The report of a landing verb that land's squash (or a squash step inside land or publish) refused, in the cli's
//! own words: land's, gitio's and oplog's Display texts are never printed; only an error's refnames, oids, op ids,
//! keys and trailer names and values are, and through oplog_failure_report, for the Oplog arm's git failure the
//! GitError's args, exit code and first stderr line, and for a protected ref its protector; a signing failure's
//! signer output is printed through commit_signing_report.
//! An op log lock error is busy_lock_report's report, which prints oplog's own text only for a lock error it has no
//! words for (any other lock error).

use land::SquashError;
use wuji_types::{OplogError, WUJI_CHANGE_ID_KEY};

use super::{landing_refusal, oplog_failure_report, ref_missing_refusal};
use crate::lock::busy_lock_report;
use crate::report::{commit_signing_report, failure_report, Report};

/// - Git: commit_signing_report for a squash commit git could not sign; else, and Trailers, failure_report (exit 5)
///   naming what failed.
/// - Oplog with a Lock: busy_lock_report, so a held, taken-over or contended op log lock is busy (exit 4), a held one
///   naming its holder, its line ending that the new squash commit was written and no ref moved: the op log is
///   written only by the op that records a new squash (squash's, or squash-part's), after that commit is made through
///   the commit hooks. Any other lock error is lock_report's.
/// - Every other Oplog: oplog_failure_report; a git failure is exit 5 naming git's args, exit code and first stderr
///   line, a protected ref is refused (exit 3) naming the ref and its protector, any other is exit 5.
/// - ChangeId: refused, a malformed Wuji-Change-Id or no new change ID; the next step in words.
/// - RefMissing: ref_missing_refusal, naming the ref.
/// - AttrSourceMissing, Unrelated: refused, naming the commits.
/// - OpFailed, OpRepeated: refused, naming the record's op id or key; the next step is a repeat.
/// - TrailerMissing: refused, naming the commit and the trailer; the next step is to name the commit at the zone's
///   squash ref, or to make the squash again.
/// - TrailerMalformed: refused, naming the commit, the trailer and its value; the next step is to make the squash
///   again.
/// - RequestsMalformed: refused, naming the commit and how squash reads a message's request lines (a squash with
///   or without a caller's message); the next step is to make the squash again.
///
/// Every refusal is exit 3, outcome "refused", with no fields.
pub fn squash_error_report(verb: &str, error: &SquashError) -> Report {
    let refused = |line: String, owner: &str, next: String| landing_refusal(verb, vec![line], owner, next);
    match error {
        SquashError::Git(error) => commit_signing_report(verb, error, None).unwrap_or_else(|| {
            failure_report(verb, "git failed while reading the branches or writing the squash commit")
        }),
        SquashError::Oplog(OplogError::Lock(lock)) => {
            busy_lock_report(verb, lock, "the new squash commit was written; no ref moved")
        }
        SquashError::Oplog(error) => oplog_failure_report(verb, error),
        SquashError::Trailers(_) => {
            failure_report(verb, "the Wuji trailers of a squash or zone commit could not be read")
        }
        SquashError::ChangeId(_) => refused(
            format!("a zone commit carries a malformed {WUJI_CHANGE_ID_KEY}, or no new change ID could be drawn"),
            "the zone branch's commits",
            format!(
                "read the zone's {WUJI_CHANGE_ID_KEY} trailers with git log, mend the malformed one through a \
                 request, then repeat the same command"
            ),
        ),
        SquashError::RefMissing { refname } => ref_missing_refusal(verb, refname),
        SquashError::AttrSourceMissing { commit } => refused(
            format!("commit {commit}, the merge's attribute source, does not exist; nothing was written"),
            "the repository's objects",
            format!("fetch or restore commit {commit}, then repeat the same command"),
        ),
        SquashError::Unrelated { origin, source } => refused(
            format!("the zone tip {source} shares no history with origin {origin}; nothing was squashed"),
            "the zone branch",
            "rebuild the zone branch from origin, then repeat the same command".to_string(),
        ),
        SquashError::OpFailed(record) => refused(
            format!("op {} moved nothing: the squash ref was not at its expected value", record.op_id),
            "the squash ref",
            "repeat the same command; it reads the refs afresh".to_string(),
        ),
        SquashError::OpRepeated(record) => refused(
            format!("op key {} is already done in the op log, so nothing moved", record.key),
            "the op log",
            "repeat the same command".to_string(),
        ),
        SquashError::TrailerMissing { commit, trailer } => refused(
            format!("commit {commit} carries no {trailer} trailer, so it is not a squash Wuji wrote"),
            &format!("the commit {commit}"),
            "name the commit at refs/wuji/squash/<zone> or refs/wuji/request-squash/<zone>/<request>, or make the \
             squash again: ccwuji squash <zone> --actor <name>"
                .to_string(),
        ),
        SquashError::TrailerMalformed { commit, trailer, value } => refused(
            format!("commit {commit}'s {trailer} trailer holds {value:?}, which is not a change ID or a commit id"),
            &format!("the commit {commit}"),
            "make the squash again: ccwuji squash <zone> --actor <name>".to_string(),
        ),
        SquashError::RequestsMalformed { commit } => refused(
            format!(
                "commit {commit}'s message does not list its requests as squash reads them: one \"- <request>: ...\" \
                 line each in the paragraph before the trailers, as many as a \"<zone>: <n> requests\" subject counts"
            ),
            &format!("the commit {commit}"),
            "make the squash again: ccwuji squash <zone> --actor <name>".to_string(),
        ),
    }
}
