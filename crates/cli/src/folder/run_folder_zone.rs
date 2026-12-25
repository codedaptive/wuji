use std::path::Path;

use folders::make_zone_folder_waiting;
use folders::plan::zone_branch;
use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::{LockName, Oid};

use super::{folder_error_report, folder_made_report, folder_setup_for};
use crate::config::{origin_tip, Config};
use crate::context::{repository_error, repository_report};
use crate::lock::{folder_wait, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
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
        None => origin_start(&git, zone, &config.origin_branch),
    };
    let start = match start {
        Ok(commit) => commit,
        Err(report) => return report,
    };
    let path = cwd.join(path);
    let key = op_key(context.args.key.as_deref(), "folder-zone", &path, &[]);
    let lock = LockName::Join(zone.to_string());
    locked_act_waiting(&git, &common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, None, || {
        let setup = folder_setup_for(&git, path.clone(), config, &context.actor);
        let record = with_op_log(&git, &common, |log| {
            make_zone_folder_waiting(&setup, log, zone, paths, start.as_ref(), folder_wait(context.folders_wait))
        })
        .map_err(|error| folder_error_report("zone", &error))?;
        Ok(folder_made_report("zone", &path, &record))
    })
    .unwrap_or_else(|report| report)
}

fn origin_start(git: &Git, zone: &str, origin_branch: &str) -> Result<Option<Oid>, Report> {
    let failure = |error: wuji_types::GitError| failure_report(VERB, &error.to_string());
    let Ok(branch) = zone_branch(zone) else { return Ok(None) };
    if git.read_ref(&format!("refs/heads/{branch}")).map_err(failure)?.is_some() {
        return Ok(None);
    }
    origin_tip(origin_branch, |rev| git.rev_parse(rev)).map_err(failure)
}
