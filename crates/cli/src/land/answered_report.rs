//! answered_report: the report of land's batch answer for one squash, before the settled paths, with the
//! integration folder moved on Landed. land_checked calls it for a plain landing and for a landing on a resolution.
//! No sibling test: it runs git, the op log and the integration folder's move; land_report_tests and landing's
//! evidence_refusal_report_tests cover its decisions, and the integration tests in
//! crates/cli/tests/land_runs/land_flow/ cover it through the binary, as run_land's header lists them.

use std::path::Path;
use std::time::Duration;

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

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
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
    folders_wait: Duration,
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
        folders_wait,
    )?;
    Ok(land_report(squash, &BatchLandAnswer::Landed { integration: after }, &batch, folder.as_deref()))
}
