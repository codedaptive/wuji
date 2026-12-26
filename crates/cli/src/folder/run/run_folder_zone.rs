use std::path::Path;

use folders::make_zone_folder_waiting;
use gitio::Git;
use verbs::config::{origin_tip, Config};
use verbs::context::{repository_error, repository_report};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{zone_branch, LockName, Oid};

use crate::folder::{folder_made_report, folder_setup_for, own_folder_error_report};
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub fn run_folder_zone(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    zone: &str,
    path: &Path,
    start: Option<&str>,
    paths: &[String],
) -> Report {
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let start = match start {
        Some(rev) => super::resolve_start::resolve_start(&git, rev).map(Some),
        None => origin_start(&git, zone, config),
    };
    let start = match start {
        Ok(commit) => commit,
        Err(report) => return report,
    };
    let path = cwd.join(path);
    let key = op_key(context.args.key.as_deref(), "folder-zone", &path, &[]);
    let lock = LockName::Join(zone.to_string());
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            let setup = folder_setup_for(&git, path.clone(), config, &context.actor);
            let wait = folder_wait(context.folders_wait);
            let record = make_zone_folder_waiting(&setup, log, zone, paths, start.as_ref(), wait)
                .map_err(|error| own_folder_error_report("zone", &error, &path))?;
            Ok(folder_made_report("zone", &path, &record))
        }))
    })
    .unwrap_or_else(|report| report)
}

fn origin_start(git: &Git, zone: &str, config: &Config) -> Result<Option<Oid>, Report> {
    let failure = |error: wuji_types::GitError| failure_report(VERB, &error.to_string());
    let Ok(branch) = zone_branch(zone) else { return Ok(None) };
    if git.read_ref(&format!("refs/heads/{branch}")).map_err(failure)?.is_some() {
        return Ok(None);
    }
    origin_tip(config.require_origin_branch(VERB)?, |rev| git.rev_parse(rev)).map_err(failure)
}
