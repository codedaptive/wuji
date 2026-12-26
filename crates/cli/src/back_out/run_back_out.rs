use std::path::Path;
use std::time::Duration;

use gitio::Git;
use verbs::config::Config;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{BatchBackOutAnswer, LandRefs, LockName, Oid};

use super::back_out_report;
use crate::args::no_arguments_report;
use crate::guard::guard_refs_for;
use crate::integration_folder::{
    finish_stopped_move, move_integration_folder, note_finished_move, stopped_before_move, RefusedMoveNext,
};
use crate::landing::land_error_report;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "back-out";
/// The same command run again, which a refused integration folder move's next ends with.
const REPEAT: &str = "ccwuji back-out --actor <name>";

pub fn run_back_out(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before back-out runs");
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
    let integration = &refs.integration_branch;
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let finished =
                finish_stopped_move(&git, log, config, &common, VERB, integration, &context.actor, REPEAT, context.folders_wait)?;
            back_out(&git, log, config, &refs, integration, &context.actor, context.folders_wait)
                .map(|report| note_finished_move(report, finished.as_ref()))
                .map_err(|report| note_finished_move(report, finished.as_ref()))
        }))
    })
    .unwrap_or_else(|report| report)
}

fn back_out<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    refs: &LandRefs,
    integration: &str,
    actor: &str,
    folders_wait: Duration,
) -> Result<Report, Report> {
    let before = integration_tip(git, integration)?;
    let answer =
        land::back_out_batch(git, log, &System, refs, actor).map_err(|error| land_error_report(VERB, &error, integration))?;
    let BatchBackOutAnswer::BackedOut { change_id, change_ids } = &answer else {
        return Ok(back_out_report(&answer, &before, None));
    };
    let after = integration_tip(git, integration).map_err(|error| {
        let line = if change_ids.len() <= 1 {
            format!("backed out change {change_id}")
        } else {
            let ids = change_ids.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            format!("backed out changes {ids} (in landing order)")
        };
        stopped_before_move(&line, error, REPEAT)
    })?;
    let done = back_out_report(&answer, &after, None).lines.remove(0);
    let folder = move_integration_folder(
        git,
        log,
        config,
        VERB,
        integration,
        &before,
        &after,
        actor,
        &done,
        REPEAT,
        RefusedMoveNext::Repeat,
        folders_wait,
    )?;
    Ok(back_out_report(&answer, &after, folder.as_deref()))
}

/// refs/heads/<integration>'s tip; git failing or the branch missing is failure_report in the cli's own words.
fn integration_tip(git: &Git, integration: &str) -> Result<Oid, Report> {
    match git.read_ref(&format!("refs/heads/{integration}")) {
        Ok(Some(tip)) => Ok(tip),
        Ok(None) => Err(failure_report(VERB, &format!("refs/heads/{integration} does not exist"))),
        Err(_) => Err(failure_report(VERB, &format!("git could not read refs/heads/{integration}"))),
    }
}
