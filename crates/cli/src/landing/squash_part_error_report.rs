//! squash_part_error_report: the report of ccwuji squash --fix or --without when land's
//! squash_part_with_commit_hooks_settling failed, in the cli's own words: land's, join's, gitio's and oplog's Display
//! texts are never printed; only an error's refnames, oids, op ids and keys are (and, for a refusing hook, its name,
//! exit code and output; for a signing failure, the signer's output; for a landing state error, the path it names,
//! and for a corrupt state file the reason that names where its text is wrong).

use wuji_types::{squash_part_refs_joined, SquashPartError};

use super::{hooked_squash_error_report, join_error_report, landing_refusal, landing_state_error_report};
use verbs::report::Report;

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
