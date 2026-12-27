use wuji_types::{LandError, OplogError, WUJI_ZONE_KEY};

use super::{landing_refusal, landing_state_error_report, oplog_failure_report, squash_error_report};
use verbs::lock::busy_lock_report;
use verbs::report::{commit_signing_report, failure_report, next_word, Report};

const LAND: &str = "land";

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
        LandError::Git(error) => commit_signing_report(verb, error, None).unwrap_or_else(|| {
            failure_report(verb, &format!("git failed while reading or moving integration: {error}"))
        }),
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
