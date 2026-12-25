//! The report of a landing verb (land, back-out, publish) that land's land_batch_checked_settling, back_out_batch or
//! one of publish's ops refused, in the cli's own words: land's, gitio's and oplog's Display texts are never
//! printed; only an error's oids, op ids and keys are, and through oplog_failure_report, for the Oplog arm's git
//! failure the GitError's args, exit code and first stderr line, and for a protected ref its refname and protector;
//! a signing failure's signer output is printed through commit_signing_report.
//! An op log lock error is lock_report's report (busy_lock_report's on land), which prints oplog's own text only for
//! a lock error it has no words for (any other lock error).

use land::LandError;
use wuji_types::{OplogError, WUJI_ZONE_KEY};

use super::{landing_refusal, landing_state_error_report, oplog_failure_report, squash_error_report};
use crate::lock::busy_lock_report;
use crate::report::{commit_signing_report, failure_report, next_word, Report};

const LAND: &str = "land";

/// - Squash: squash_error_report; State: landing_state_error_report.
/// - Git: commit_signing_report for a landing commit git could not sign; else, and Trailers, failure_report (exit 5)
///   naming what failed.
/// - Oplog with a Lock on land: busy_lock_report, so a held, taken-over or contended op log lock is busy (exit 4), a
///   held one naming its holder, its line ending that the landing's merge commit and landing state may already have
///   been written and integration did not move: land writes the landing state (after any merge commit) before its
///   one op, and a resumed landing finds it written by an earlier run. Any other lock error is lock_report's.
/// - Every other Oplog: oplog_failure_report; a held op log lock is busy (exit 4, lock_report) naming its holder, a
///   git failure is exit 5 naming git's args, exit code and first stderr line, a protected ref is refused (exit 3)
///   naming the ref and its protector, any other is exit 5.
/// - NoZone: refused, the next step is to make the squash again.
/// - NoLandingState, IntegrationElsewhere: refused, owner refs/heads/<integration_branch>; the next step finds the
///   op that moved integration in the log and restores it, the ref a fill-in word in both commands
///   (report::next_word: one shell word in plain, raw in --json).
/// - OpFailed, OpRepeated: refused, naming the record's op id or key; the next step is a repeat.
///
/// Every refusal is exit 3, outcome "refused", with no fields.
pub fn land_error_report(verb: &str, error: &LandError, integration_branch: &str) -> Report {
    let refused = |line: String, owner: &str, next: String| landing_refusal(verb, vec![line], owner, next);
    let integration_ref = format!("refs/heads/{integration_branch}");
    let ref_word = next_word(&integration_ref);
    let restore = format!(
        "find the op that moved it with ccwuji log --ref {ref_word}, then ccwuji restore <op id> {ref_word} --actor \
         <name>"
    );
    match error {
        LandError::Squash(error) => squash_error_report(verb, error),
        LandError::State(error) => landing_state_error_report(verb, error),
        LandError::Git(error) => commit_signing_report(verb, error, None)
            .unwrap_or_else(|| failure_report(verb, "git failed while reading or moving integration")),
        LandError::Oplog(OplogError::Lock(lock)) if verb == LAND => busy_lock_report(
            verb,
            lock,
            &format!(
                "the landing's merge commit and landing state may already have been written; {integration_ref} did \
                 not move"
            ),
        ),
        LandError::Oplog(error) => oplog_failure_report(verb, error),
        LandError::Trailers(_) => failure_report(verb, "the squash commit's Wuji trailers could not be read"),
        LandError::NoZone { commit } => refused(
            format!("squash commit {commit} carries no {WUJI_ZONE_KEY} trailer"),
            "the squash commit",
            "make the squash again: ccwuji squash <zone> --actor <name>".to_string(),
        ),
        LandError::NoLandingState { origin, integration } => refused(
            format!(
                "integration is at {integration}, not at origin {origin}, and no landing state names a landing in \
                 flight"
            ),
            &integration_ref,
            restore,
        ),
        LandError::IntegrationElsewhere { expected, actual } => refused(
            format!("integration is at {actual}, at neither origin nor the landed commit {expected}"),
            &integration_ref,
            restore,
        ),
        LandError::OpFailed(record) => refused(
            format!("op {} moved nothing: a ref was not at its expected value", record.op_id),
            "the landing's refs",
            "repeat the same command; it reads the refs afresh".to_string(),
        ),
        LandError::OpRepeated(record) => refused(
            format!("op key {} is already done in the op log, so nothing moved", record.key),
            "the op log",
            "repeat the same command".to_string(),
        ),
    }
}
