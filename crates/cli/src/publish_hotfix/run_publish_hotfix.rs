use std::path::Path;
use std::time::Duration;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::Config;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{CheckedPublish, HotfixOutcome, LandRefs, LockName, Oid, PublishError, PublishRecordedError};

use super::{
    as_publish_hotfix, hotfix_refusal_report, hotfix_remote_stand_report, parse_publish_hotfix_args,
    publish_hotfix_repeat, publish_hotfix_report,
};
use crate::guard::guard_refs_for;
use crate::integration_folder::{
    finish_stopped_move, integration_tip, move_integration_folder, note_finished_move, RefusedMoveNext, TipRead,
};
use crate::landing::{landing_refusal, publish_recorded_error_report, read_batch, EvidenceRefusal};
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{with_guarded_origin, with_op_log};

const VERB: &str = "publish-hotfix";

pub fn run_publish_hotfix(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before publish-hotfix runs");
    };
    let words = match parse_publish_hotfix_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = publish_hotfix_repeat(&words.commit, words.push);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let integration = &refs.integration_branch;
            let finished =
                finish_stopped_move(&git, log, config, &common, VERB, integration, &context.actor, &repeat, context.folders_wait)?;
            let hotfix = resolve(&git, &words.commit)?;
            publish_hotfix(
                &git,
                log,
                config,
                &refs,
                &context.actor,
                words.push,
                words.catch_up,
                &hotfix,
                &repeat,
                context.folders_wait,
            )
                .map(|report| note_finished_move(report, finished.as_ref()))
                .map_err(|report| note_finished_move(report, finished.as_ref()))
        }))
    })
    .unwrap_or_else(|report| report)
}

/// The commit git resolves `word` to; a word naming no commit is refused, nothing read further.
fn resolve(git: &Git, word: &str) -> Result<Oid, Report> {
    match git.rev_parse(word) {
        Ok(Some(commit)) => Ok(commit),
        Ok(None) => Err(landing_refusal(
            VERB,
            vec![format!("{word:?} names no commit; nothing was moved")],
            "the caller",
            "name the hotfix commit: ccwuji publish-hotfix <commit> --actor <name>".to_string(),
        )),
        Err(_) => Err(failure_report(VERB, &format!("git could not resolve {word:?}"))),
    }
}

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
fn publish_hotfix<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    hotfix: &Oid,
    repeat: &str,
    folders_wait: Duration,
) -> Result<Report, Report> {
    let integration = &refs.integration_branch;
    let before = integration_tip(git, VERB, integration, TipRead::BeforeWrite)?;
    let in_flight = !read_batch(git, VERB)?.is_empty();
    let rule = config.evidence.as_ref();
    let refused = |refusal: EvidenceRefusal| Ok(hotfix_refusal_report(&refusal, push, refs, hotfix));
    let hotfix_rule = config.hotfix.as_ref();
    let judged = with_guarded_origin(git, &refs.remote, push, |origin| {
        land::publish_hotfix_recorded(git, log, origin, &System, refs, actor, push, catch_up, rule, hotfix_rule, hotfix)
    })
    .map_err(|error| PublishRecordedError::Publish(PublishError::Git(error)))
    .and_then(|judged| judged)
    .map_err(|error| as_publish_hotfix(publish_recorded_error_report(&error, refs), hotfix))?;
    let outcome = match hotfix_remote_stand_report(judged, refs, hotfix)? {
        CheckedPublish::Done(outcome) => outcome,
        CheckedPublish::NoRule => return refused(EvidenceRefusal::NoRule),
        CheckedPublish::EvidenceMissing { commit, names } => {
            return refused(EvidenceRefusal::EvidenceMissing { commit, names })
        }
        CheckedPublish::OriginUnevidenced { found, names } => {
            return refused(EvidenceRefusal::OriginUnevidenced { found, names })
        }
    };
    let folder = match &outcome {
        HotfixOutcome::NotOnOrigin { .. } => None,
        HotfixOutcome::Published { .. } | HotfixOutcome::OriginMoved { .. } => {
            let after = integration_tip(git, VERB, integration, TipRead::AfterWrite)?;
            let done = format!("integration followed {} to {after}", refs.origin_branch);
            move_integration_folder(
                git,
                log,
                config,
                VERB,
                integration,
                &before,
                &after,
                actor,
                &done,
                repeat,
                RefusedMoveNext::Repeat,
                folders_wait,
            )?
        }
    };
    let zones: Vec<String> = config.zones.keys().cloned().collect();
    Ok(publish_hotfix_report(&outcome, push, refs, in_flight, &zones, folder.as_deref()))
}
