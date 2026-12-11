//! run_publish_hotfix: `ccwuji publish-hotfix <commit> [--no-push] [--catch-up]`, one commit published on origin's
//! tip outside the batch under the land lock (land publish_hotfix_recorded with the config's rule, its hotfix list
//! and catch_up under --catch-up; SPEC-cli 06, SPEC-land 11). When integration moves with origin, the integration
//! folder moves with it, as publish moves it.
//! --key names the lock holder only, never passed to the op log; repeat safety is land's (a repeat finds the local
//! origin at the hotfix, or its push intent open) and the stopped-move finish's, as publish's is.
//! No sibling test: it takes a real lock and runs git, the op log and land; parse_publish_hotfix_args_tests,
//! publish_hotfix_report_tests, hotfix_refusal_report_tests, hotfix_remote_stand_report_tests,
//! publish_hotfix_repeat_tests and as_publish_hotfix_tests cover its decisions. The integration tests in
//! crates/cli/tests/land_runs/ cover it through the binary: run_publish_hotfix_tests.rs, published with and without a
//! push, the integration folder moved; a landing in flight left as it is; not on origin, no hotfix list, evidence
//! missing and a remote moved by someone else (with and without the names), nothing moved;
//! run_publish_hotfix_catch_up_tests.rs, a remote behind and a diverged one, with and without --catch-up;
//! run_publish_not_recorded_tests.rs, a push the op log did not record; land_flow/no_integration.rs, a missing
//! integration branch refused with nothing moved.

use std::path::Path;

use gitio::{Git, Oid};
use land::{CheckedPublish, HotfixOutcome};
use oplog::{KillPidProbe, LockName};

use super::{
    as_publish_hotfix, hotfix_refusal_report, hotfix_remote_stand_report, parse_publish_hotfix_args,
    publish_hotfix_repeat, publish_hotfix_report,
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

/// Integration's tip (a missing integration branch is refused, exit 3, nothing written) and whether a landing is in
/// flight (read_batch: a landing state with members) read first; then
/// land's publish_hotfix_recorded under the config's rule, hotfix list and `catch_up`: a remote behind or diverged
/// from the local origin is hotfix_remote_stand_report's exit 3, its other refusals hotfix_refusal_report, its
/// errors publish_recorded_error_report told as publish-hotfix's (a push the op log did not record: exit 5). When
/// integration's tip moved (it followed the origin to the hotfix, or to the remote's commit a catch-up took in),
/// the integration folder is moved with it first; a refused move is its own report. The rest is
/// publish_hotfix_report, its next naming the config's zones.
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
            .map_err(|error| as_publish_hotfix(publish_recorded_error_report(&error, &refs), hotfix))?;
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
