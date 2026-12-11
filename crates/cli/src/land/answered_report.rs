//! answered_report: the report of land's batch answer for one squash, before the settled paths, with the
//! integration folder moved on Landed. land_checked calls it for a plain landing and for a landing on a resolution.
//! No sibling test: it runs git, the op log and the integration folder's move; land_report_tests and landing's
//! evidence_refusal_report_tests cover its decisions, and the integration tests in
//! crates/cli/tests/land_runs/land_flow/ cover it through the binary, as run_land's header lists them.

use std::path::Path;

use ::land::{BatchLandAnswer, EvidenceChecked, LandRefs, Squash};
use gitio::{Git, Oid};
use oplog::read_op_log;

use super::land_report;
use super::run_land::VERB;
use crate::config::Config;
use crate::integration_folder::{
    integration_tip, last_integration_old, move_integration_folder, stopped_before_move, RefusedMoveNext,
    TipRead,
};
use crate::landing::{evidence_refusal_report, read_batch, EvidenceRefusal};
use crate::report::{failure_report, Report};

/// The report of land's answer, before the settled paths: NoRule or EvidenceMissing is evidence_refusal_report,
/// nothing moved. Conflicted, Busy and ZoneInBatch move no folder; Conflicted also reads the landing batch. On Landed
/// integration's tip is read again (`after`; a branch missing then is a failure, not ref_missing_refusal) and
/// reported as its tip (a repeat of an earlier member answers that member's commit), then the op log and the batch
/// are read: each of those reads' errors is exit 3 "folder-not-moved" led by the landed line (stopped_before_move;
/// without the tip when the tip read failed), `repeat` as next. The folder moves, with `config`'s receipts, to `after`
/// from the old value of the last op that moved integration (last_integration_old), or `before` when there is none or
/// it is `after`; a repeat re-runs that move. A refused move's next clears what blocks the folder, backs out the batch
/// and lands again each squash that stands (RefusedMoveNext::BackOutThenLandAgain).
#[allow(clippy::too_many_arguments)] // nine inputs, each a distinct fact of the landing and its repeat
pub(super) fn answered_report(
    git: &Git,
    config: &Config,
    common: &Path,
    refs: &LandRefs,
    squash: &Squash,
    answer: EvidenceChecked<BatchLandAnswer>,
    before: Oid,
    actor: &str,
    repeat: &str,
) -> Result<Report, Report> {
    let integration = &refs.integration_branch;
    let answer = match answer {
        EvidenceChecked::Done(answer) => answer,
        EvidenceChecked::NoRule => return Ok(evidence_refusal_report(&EvidenceRefusal::NoRule, None, refs)),
        EvidenceChecked::EvidenceMissing { commit, names } => {
            return Ok(evidence_refusal_report(&EvidenceRefusal::EvidenceMissing { commit, names }, None, refs))
        }
    };
    match &answer {
        BatchLandAnswer::Landed { .. } => {}
        BatchLandAnswer::Conflicted { .. } => return Ok(land_report(squash, &answer, &read_batch(git, VERB)?, None)),
        BatchLandAnswer::Busy { .. } | BatchLandAnswer::ZoneInBatch { .. } => {
            return Ok(land_report(squash, &answer, &[], None))
        }
    }
    let after = integration_tip(git, VERB, integration, TipRead::AfterWrite).map_err(|error| {
        stopped_before_move(&format!("landed change {} (commit {})", squash.change_id, squash.commit), error, repeat)
    })?;
    let done = format!("landed change {}: integration is at {after}", squash.change_id);
    let log = read_op_log(common).map_err(|_| {
        stopped_before_move(&done, failure_report(VERB, "the op log could not be read"), repeat)
    })?;
    // An old equal to `after` is replaced by `before`: move_integration_folder answers Ok(None) ("no integration
    // folder to move") when old == new, which would be false when a folder exists; old == after happens only when
    // the log's last integration op is a move of integration back to that op's old value that the op log does not
    // hold (last_integration_old skips moves that leave the ref where it was).
    let old = last_integration_old(&log.records, &format!("refs/heads/{integration}"))
        .filter(|old| *old != after)
        .unwrap_or(before);
    let batch = read_batch(git, VERB).map_err(|error| stopped_before_move(&done, error, repeat))?;
    let folder = move_integration_folder(
        git,
        config,
        VERB,
        integration,
        &old,
        &after,
        actor,
        &done,
        repeat,
        RefusedMoveNext::BackOutThenLandAgain,
    )?;
    Ok(land_report(squash, &BatchLandAnswer::Landed { integration: after }, &batch, folder.as_deref()))
}
