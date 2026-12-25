use std::time::Duration;

use gitio::Git;
use wuji_system::System;
use wuji_types::{CheckedPublish, LandRefs, PublishAnswer, PublishError, PublishRecordedError};

use super::{publish_report, remote_stand_report, PublishWords};
use verbs::config::Config;
use crate::integration_folder::{integration_tip, move_integration_folder, RefusedMoveNext, TipRead};
use crate::landing::{
    evidence_refusal_report, landing_state_error_report, publish_recorded_error_report, read_batch, read_resolutions,
    EvidenceRefusal,
};
use verbs::report::Report;
use crate::with_guarded_origin;

const VERB: &str = "publish";

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub(crate) fn publish_batch<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    refs: &LandRefs,
    actor: &str,
    words: PublishWords,
    repeat: &str,
    config: &Config,
    folders_wait: Duration,
) -> Result<Report, Report> {
    let push = words.push;
    let integration = &refs.integration_branch;
    let before = integration_tip(git, VERB, integration, TipRead::BeforeWrite)?;
    let batch = read_batch(git, VERB)?;
    let members = land::read_landing_requests(git, &System)
        .map(Option::unwrap_or_default)
        .map_err(|error| landing_state_error_report(VERB, &error))?;
    let zones: Vec<String> = batch
        .into_iter()
        .filter(|member| !members.iter().any(|(change_id, _, _)| *change_id == member.change_id.to_string()))
        .map(|member| member.zone)
        .collect();
    let requests: Vec<(String, String)> = members.into_iter().map(|(_, zone, request)| (zone, request)).collect();
    let resolutions = read_resolutions(git, VERB)?;
    let refused = |refusal: EvidenceRefusal| Ok(evidence_refusal_report(&refusal, Some(push), refs));
    let rule = config.evidence.as_ref();
    let judged = with_guarded_origin(git, &refs.remote, push, |origin| {
        land::publish_with_push_judged_recorded(git, log, origin, &System, refs, actor, push, words.catch_up, rule)
    })
    .map_err(|error| PublishRecordedError::Publish(PublishError::Git(error)))
    .and_then(|judged| judged)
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
            return Ok(publish_report(&outcome.answer, outcome.pushed, push, refs, &zones, &requests, &resolutions, None));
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
        log,
        config,
        VERB,
        integration,
        &before,
        found,
        actor,
        &done,
        repeat,
        RefusedMoveNext::Repeat,
        folders_wait,
    )?;
    Ok(publish_report(&outcome.answer, outcome.pushed, push, refs, &zones, &requests, &resolutions, folder.as_deref()))
}
