//! publish_batch: the landing batch published by land's publish_with_push_judged_recorded, under the land lock the
//! caller holds, and reported in the cli's words.
//! No sibling test: it runs git, land and the integration folder move; remote_stand_report_tests, publish_report_tests
//! and landing's evidence_refusal_report_tests, publish_error_report_tests, publish_recorded_error_report_tests and
//! remote_stand_refusal_tests cover its reports. The integration tests
//! crates/cli/tests/land_runs/run_publish_catch_up_tests.rs, run_publish_tests.rs, run_publish_no_push_tests.rs,
//! run_publish_not_recorded_tests.rs and land_flow/* (land_flow/resolution.rs the resolved members named) cover it
//! through the binary.

use gitio::Git;
use land::{CheckedPublish, LandRefs, PublishAnswer};

use super::{publish_report, remote_stand_report, PublishWords};
use crate::config::Config;
use crate::integration_folder::{integration_tip, move_integration_folder, RefusedMoveNext, TipRead};
use crate::landing::{
    evidence_refusal_report, publish_recorded_error_report, read_batch, read_resolutions, EvidenceRefusal,
};
use crate::report::Report;

const VERB: &str = "publish";

/// integration's tip read (integration_tip; a missing integration branch is refused, exit 3, nothing written), then
/// the batch's zones in landing order (read_batch) and its members landed on a resolution (read_resolutions), both
/// before land removes the landing state (no state is none of either), then land's publish_with_push_judged_recorded
/// under `config`'s evidence rule with `words`' push and catch_up. A remote behind or diverged is reported by
/// remote_stand_report, with no folder move; the evidence rule's refusals by evidence_refusal_report, with no folder
/// move; an error by publish_recorded_error_report (a push the op log did not record is exit 5, next a plain
/// publish). On OriginMoved the integration folder is moved with integration onto `found` with `config`'s receipts,
/// its done line naming the remote's origin branch under push on and the local one under push off, and a refused
/// move names `repeat`. Published, OriginMoved and NothingToPublish are reported by publish_report with the zones and
/// the resolutions read.
pub(crate) fn publish_batch(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    words: PublishWords,
    repeat: &str,
    config: &Config,
) -> Result<Report, Report> {
    let push = words.push;
    let integration = &refs.integration_branch;
    let before = integration_tip(git, VERB, integration, TipRead::BeforeWrite)?;
    let zones: Vec<String> = read_batch(git, VERB)?.into_iter().map(|member| member.zone).collect();
    let resolutions = read_resolutions(git, VERB)?;
    let refused = |refusal: EvidenceRefusal| Ok(evidence_refusal_report(&refusal, Some(push), refs));
    let rule = config.evidence.as_ref();
    let judged = land::publish_with_push_judged_recorded(git, refs, actor, push, words.catch_up, rule)
        .map_err(|error| publish_recorded_error_report(&error, refs))?;
    let outcome = match remote_stand_report(judged, refs) {
        Err(report) => return Ok(report),
        Ok(CheckedPublish::Done(outcome)) => outcome,
        Ok(CheckedPublish::NoRule) => return refused(EvidenceRefusal::NoRule),
        Ok(CheckedPublish::EvidenceMissing { commit, names }) => {
            return refused(EvidenceRefusal::EvidenceMissing { commit, names })
        }
        Ok(CheckedPublish::OriginUnevidenced { found, names }) => {
            return refused(EvidenceRefusal::OriginUnevidenced { found, names })
        }
    };
    let found = match &outcome.answer {
        PublishAnswer::OriginMoved { found } => found,
        PublishAnswer::Published { .. } | PublishAnswer::NothingToPublish => {
            return Ok(publish_report(&outcome.answer, outcome.pushed, push, refs, &zones, &resolutions, None));
        }
    };
    let origin_branch = &refs.origin_branch;
    let done = if push {
        format!("someone else moved {}'s {origin_branch} to {found}; integration is back on it", refs.remote)
    } else {
        format!("the local {origin_branch} was moved to {found}; integration is back on it")
    };
    let folder = move_integration_folder(
        git,
        config,
        VERB,
        integration,
        &before,
        found,
        actor,
        &done,
        repeat,
        RefusedMoveNext::Repeat,
    )?;
    Ok(publish_report(&outcome.answer, outcome.pushed, push, refs, &zones, &resolutions, folder.as_deref()))
}
