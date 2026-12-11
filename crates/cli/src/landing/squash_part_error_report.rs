//! squash_part_error_report: the report of ccwuji squash --fix or --without when land's
//! squash_part_with_commit_hooks_settling failed, in the cli's own words: land's, join's, gitio's and oplog's Display
//! texts are never printed; only an error's refnames, oids, op ids and keys are (and, for a refusing hook, its name,
//! exit code and output; for a signing failure, the signer's output; for a landing state error, the path it names,
//! and for a corrupt state file the reason that names where its text is wrong).

use join::JoinError;
use land::{squash_part_refs_joined, SquashPartError};

use super::{hooked_squash_error_report, landing_refusal, landing_state_error_report};
use crate::report::{commit_signing_report, failure_report, Report};

/// Every Join arm's last line: a replay that stops before it answers comes before the one op, so nothing moved.
const NOTHING_MOVED: &str = "nothing moved";
/// The next of a zone commit replay cannot take.
const ONE_PARENT_NEXT: &str =
    "rewrite the zone's commits as one-parent commits with author dates, then repeat the same command";

/// - Squash: as hooked_squash_error_report words it.
/// - State: as landing_state_error_report words it.
/// - Join: a replay of a zone commit, putting the zone in its new order, stopped before it answered clean or
///   conflicted. Git for a replayed commit git could not sign: commit_signing_report. Every other Git and
///   TipNotReplayed: failure_report (exit 5) naming what failed. OntoMissing, TipMissing, MergeCommit, RootCommit,
///   EmptyAuthorDate: refused (exit 3, no fields), naming the commit or ref, its owner and the next step. Each but
///   the signing report ends with the line that nothing moved.
/// - OpFailed, OpRepeated: refused (exit 3, no fields), naming both refs the land-squash-part op moves, the squash
///   ref then the zone branch.
pub(crate) fn squash_part_error_report(verb: &str, error: &SquashPartError) -> Report {
    match error {
        SquashPartError::Squash(error) => hooked_squash_error_report(verb, error),
        SquashPartError::State(error) => landing_state_error_report(verb, error),
        SquashPartError::Join(error) => join_error_report(verb, error),
        SquashPartError::OpFailed(record) => landing_refusal(
            verb,
            vec![format!(
                "op {} moved nothing: {} was not at its expected value",
                record.op_id,
                squash_part_refs_joined(record, " or ")
            )],
            "the squash ref and the zone branch",
            "repeat the same command; it reads the refs afresh".to_string(),
        ),
        SquashPartError::OpRepeated(record) => landing_refusal(
            verb,
            vec![format!(
                "op key {} is already done in the op log, so this attempt moved neither {}",
                record.key,
                squash_part_refs_joined(record, " nor ")
            )],
            "the op log",
            "repeat the same command".to_string(),
        ),
    }
}

/// A replay that stopped before it could answer clean or conflicted, arm by arm.
fn join_error_report(verb: &str, error: &JoinError) -> Report {
    let refused = |line: String, owner: &str, next: String| {
        landing_refusal(verb, vec![line, NOTHING_MOVED.to_string()], owner, next)
    };
    let history = |line: String| refused(line, "the zone's history", ONE_PARENT_NEXT.to_string());
    match error {
        JoinError::Git(error) => commit_signing_report(verb, error, None)
            .unwrap_or_else(|| failed(verb, "git failed while replaying a zone commit")),
        JoinError::OntoMissing(commit) => refused(
            format!("commit {commit} does not exist here, so no zone commit can be replayed onto it"),
            "the repository's objects",
            format!("fetch or restore commit {commit}, then repeat the same command"),
        ),
        JoinError::TipMissing(refname) => refused(
            format!("{refname} does not exist, so it cannot be replayed"),
            "the repository's branches",
            format!("create {refname}, then repeat the same command"),
        ),
        JoinError::MergeCommit(commit) => history(format!("zone commit {commit} is a merge, so replay cannot take it")),
        JoinError::RootCommit(commit) => {
            history(format!("zone commit {commit} has no parent, so replay cannot take it"))
        }
        JoinError::EmptyAuthorDate(commit) => {
            history(format!("zone commit {commit} has an empty author date, so replay cannot take it"))
        }
        JoinError::TipNotReplayed(refname) => failed(verb, &format!("git's replay gave no update for {refname}")),
    }
}

/// A failure (exit 5): `what`, then the line that nothing moved.
fn failed(verb: &str, what: &str) -> Report {
    let mut report = failure_report(verb, what);
    report.lines.push(NOTHING_MOVED.to_string());
    report
}
