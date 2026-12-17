use std::path::Path;

use gitio::{Git, Oid};
use land::{CheckedPublish, HotfixOutcome, PublishError, PublishRecordedError};
use oplog::{KillPidProbe, LockName};

use super::{
    as_publish_hotfix, hotfix_push_refused_report, hotfix_refusal_report, hotfix_remote_stand_report,
    parse_publish_hotfix_args, publish_hotfix_repeat, publish_hotfix_report,
};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::integration_folder::{
    finish_stopped_move, integration_tip, move_integration_folder, note_finished_move, RefusedMoveNext, TipRead,
};
use crate::landing::{landing_refusal, publish_recorded_error_report, read_batch, EvidenceRefusal};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "publish-hotfix";

/// Words parse_publish_hotfix_args refuses are publish-hotfix's usage report, exit 2, before the verb runs git. Then,
/// under the land lock after recover (locked_act), keyed by --key or op_key("publish-hotfix", the common dir): a
/// stopped integration folder move finished first (finish_stopped_move), then `hotfix`. A finished stopped move is
/// the first line of every report after it (note_finished_move). The repeat a refused folder move's next ends with is
/// publish_hotfix_repeat's: the commit as it was given goes in through report::next_word, quoted in plain, raw in
/// --json.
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
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = publish_hotfix_repeat(&words.commit, words.push);
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let integration = &config.integration_branch;
        let finished = finish_stopped_move(&git, config, &common, VERB, integration, &context.actor, &repeat)?;
        let hotfix = resolve(&git, &words.commit)?;
        publish_hotfix(&git, config, &context.actor, words.push, words.catch_up, &hotfix, &repeat)
            .map(|report| note_finished_move(report, finished.as_ref()))
            .map_err(|report| note_finished_move(report, finished.as_ref()))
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

fn publish_hotfix(
    git: &Git,
    config: &Config,
    actor: &str,
    push: bool,
    catch_up: bool,
    hotfix: &Oid,
    repeat: &str,
) -> Result<Report, Report> {
    let refs = guard_refs_for(config);
    let integration = &refs.integration_branch;
    let before = integration_tip(git, VERB, integration, TipRead::BeforeWrite)?;
    let in_flight = !read_batch(git, VERB)?.is_empty();
    let rule = config.evidence.as_ref();
    let refused = |refusal: EvidenceRefusal| Ok(hotfix_refusal_report(&refusal, push, &refs, hotfix));
    let judged =
        land::publish_hotfix_recorded(git, &refs, actor, push, catch_up, rule, config.hotfix.as_ref(), hotfix)
            .map_err(|error| match &error {
                PublishRecordedError::Publish(PublishError::PushRefused { refname, refusal }) => {
                    hotfix_push_refused_report(&refs, refname, refusal, hotfix)
                }
                _ => as_publish_hotfix(publish_recorded_error_report(&error, &refs), hotfix),
            })?;
    let outcome = match hotfix_remote_stand_report(judged, &refs, hotfix)? {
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
                config,
                VERB,
                integration,
                &before,
                &after,
                actor,
                &done,
                repeat,
                RefusedMoveNext::Repeat,
            )?
        }
    };
    let zones: Vec<String> = config.zones.keys().cloned().collect();
    Ok(publish_hotfix_report(&outcome, push, &refs, in_flight, &zones, folder.as_deref()))
}
