//! land_checked: one squash landed on integration as a member of the landing batch (land
//! land_batch_checked_settling, under the config's evidence rule, each conflicted path the config's `receipts` list
//! matches settled to integration's side) and the integration folder moved with integration. run_land calls it
//! under the land lock.
//! No sibling test: it runs git, the op log and land; land_report_tests, with_receipts_tests, with_settled_tests
//! and landing's land_error_report_tests and evidence_refusal_report_tests cover its decisions. The integration
//! tests in crates/cli/tests/land_runs/land_flow/ cover it through the binary: landing.rs, batch.rs, killed.rs,
//! stopped.rs and evidence_land.rs, as run_land's header lists them.

use std::path::Path;

use ::land::{BatchLandAnswer, EvidenceChecked, LandRefs, Squash};
use gitio::{Git, Oid};
use join::Settled;
use oplog::read_op_log;

use super::land_report;
use super::run_land::VERB;
use crate::config::{with_receipts, Config};
use crate::integration_folder::{
    integration_tip, last_integration_old, move_integration_folder, stopped_before_move, RefusedMoveNext,
};
use crate::landing::{
    evidence_refusal_report, land_error_report, read_batch, resolve_squash, EvidenceRefusal, SquashName,
};
use crate::report::{failure_report, with_settled, Report};

/// The squash at `commit` read (resolve_squash), integration's tip read (`before`), and land's
/// land_batch_checked_settling under the config's evidence rule with its receipts (with_receipts); an error is
/// land_error_report. Every report returned after land answers, an error's included, carries the settled paths
/// (with_settled, onto "integration"); answered_report builds it.
pub(crate) fn land_checked(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    commit: Oid,
    actor: &str,
    repeat: &str,
    config: &Config,
) -> Result<Report, Report> {
    let squash = resolve_squash(git, VERB, &SquashName::Commit(commit))?;
    let before = integration_tip(git, VERB, &refs.integration_branch)?;
    let Settled { answer, settled } = with_receipts(config, |receipts| {
        ::land::land_batch_checked_settling(git, refs, &squash, actor, config.evidence.as_ref(), receipts)
    })
    .map_err(|error| land_error_report(VERB, &error, &refs.integration_branch))?;
    let settle = |report| with_settled(report, &settled, "integration");
    answered_report(git, common, refs, &squash, answer, before, actor, repeat).map(settle).map_err(settle)
}

/// The report of land's answer, before the settled paths: NoRule or EvidenceMissing is evidence_refusal_report,
/// nothing moved. Conflicted, Busy and ZoneInBatch move no folder; Conflicted also reads the landing batch. On Landed
/// integration's tip is read again (`after`) and reported as its tip (a repeat of an earlier member answers that
/// member's commit), then the op log and the batch are read: each of those reads' errors is exit 3
/// "folder-not-moved" led by the landed line (stopped_before_move; without the tip when the tip read failed),
/// `repeat` as next. The folder moves to `after` from the old value of the last op that moved integration
/// (last_integration_old), or `before` when there is none or it is `after`; a repeat re-runs that move. A refused
/// move's next clears what blocks the folder, backs out the batch and lands again each squash that stands
/// (RefusedMoveNext::BackOutThenLandAgain).
#[allow(clippy::too_many_arguments)] // eight inputs, each a distinct fact of the landing and its repeat
fn answered_report(
    git: &Git,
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
    let after = integration_tip(git, VERB, integration).map_err(|error| {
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
