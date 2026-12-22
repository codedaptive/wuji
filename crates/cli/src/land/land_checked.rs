//! land_checked: one squash landed on integration as a member of the landing batch, under the config's evidence
//! rule, each conflicted path the config's `receipts` list matches settled to integration's side, and the
//! integration folder moved with integration: by land's land_batch_checked_settling, or, with a resolution, by
//! land_batch_checked_with_resolution. run_land calls it under the land lock.
//! No sibling test: it runs git, the op log and land; land_report_tests, resolution_refusal_report_tests,
//! with_repeat_next_tests, with_resolution_tests, with_receipts_tests, with_settled_tests and landing's
//! land_error_report_tests, landing_state_error_report_tests and evidence_refusal_report_tests cover its decisions.
//! The integration tests in crates/cli/tests/land_runs/land_flow/ cover it through the binary, as run_land's header
//! lists them.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ::land::{BatchLandAnswer, EvidenceChecked, LandRefs, ResolvedLandAnswer, Squash};
use gitio::Git;
use join::Settled;

use super::answered_report::answered_report;
use super::run_land::VERB;
use super::{resolution_refusal_report, with_repeat_next, with_resolution, LandWords};
use crate::config::{with_receipts, Config};
use crate::integration_folder::{integration_tip, TipRead};
use crate::landing::{land_error_report, landing_state_error_report, resolve_squash, SquashName};
use crate::report::{with_settled, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub(crate) fn land_checked(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    words: &LandWords,
    actor: &str,
    repeat: &str,
    config: &Config,
    folders_wait: Duration,
) -> Result<Report, Report> {
    let squash = resolve_squash(git, VERB, &SquashName::Commit(words.commit.clone()))?;
    let before = integration_tip(git, VERB, &refs.integration_branch, TipRead::BeforeWrite)?;
    let land_error = |error| land_error_report(VERB, &error, &refs.integration_branch);
    let Some(resolution) = &words.resolution else {
        let Settled { answer, settled } = with_receipts(config, |receipts| {
            ::land::land_batch_checked_settling(git, refs, &squash, actor, config.evidence.as_ref(), receipts)
        })
        .map_err(land_error)?;
        let settle = |report| with_settled(report, &settled, "integration");
        return answered_report(git, config, common, refs, &squash, answer, before, actor, repeat, folders_wait)
            .map(settle)
            .map_err(settle);
    };
    let Settled { answer, settled } = with_receipts(config, |receipts| {
        let rule = config.evidence.as_ref();
        ::land::land_batch_checked_with_resolution(git, refs, &squash, resolution, actor, rule, receipts)
    })
    .map_err(land_error)?;
    let settle = |report| with_settled(report, &settled, "integration");
    let answer = match batch_answer(answer) {
        Ok(answer) => answer,
        Err(outside) => return Ok(settle(resolution_refusal_report(&squash, resolution, outside.as_deref()))),
    };
    let landed = matches!(answer, EvidenceChecked::Done(BatchLandAnswer::Landed { .. }));
    let plain = format!("ccwuji land {} --actor <name>", words.commit);
    let resolved = |report| settle(with_repeat_next(report, &plain, repeat));
    answered_report(git, config, common, refs, &squash, answer, before, actor, repeat, folders_wait)
        .and_then(|report| if landed { with_recorded_resolution(git, &squash, report) } else { Ok(report) })
        .map(resolved)
        .map_err(resolved)
}

/// land's answer on a resolution as the plain landing's answer: Batch's answer as Done, NoRule and EvidenceMissing
/// as they are. The Err is resolution_refusal_report's input: None for NotConflicted, the paths for
/// OutsideConflicts.
fn batch_answer(
    answer: EvidenceChecked<ResolvedLandAnswer>,
) -> Result<EvidenceChecked<BatchLandAnswer>, Option<Vec<PathBuf>>> {
    match answer {
        EvidenceChecked::Done(ResolvedLandAnswer::Batch(answer)) => Ok(EvidenceChecked::Done(answer)),
        EvidenceChecked::Done(ResolvedLandAnswer::NotConflicted) => Err(None),
        EvidenceChecked::Done(ResolvedLandAnswer::OutsideConflicts { paths }) => Err(Some(paths)),
        EvidenceChecked::NoRule => Ok(EvidenceChecked::NoRule),
        EvidenceChecked::EvidenceMissing { commit, names } => Ok(EvidenceChecked::EvidenceMissing { commit, names }),
    }
}

/// A Landed report with the resolution land's landing state records for `squash`'s change ID (with_resolution):
/// on a repeat the one the landing used, whatever this run's word; none when the squash landed without one. A read
/// error is landing_state_error_report led by the landed report's lines, since the landing and the folder move
/// stand.
fn with_recorded_resolution(git: &Git, squash: &Squash, report: Report) -> Result<Report, Report> {
    match ::land::read_landing_resolutions(git) {
        Ok(resolutions) => {
            let id = squash.change_id.to_string();
            let recorded = resolutions.unwrap_or_default().into_iter().find(|(change, _)| *change == id);
            Ok(with_resolution(report, recorded.map(|(_, commit)| commit).as_ref()))
        }
        Err(error) => {
            let mut failed = landing_state_error_report(VERB, &error);
            failed.lines.splice(0..0, report.lines);
            Err(failed)
        }
    }
}
