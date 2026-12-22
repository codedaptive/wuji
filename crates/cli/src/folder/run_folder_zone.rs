use std::path::Path;

use folders::make_zone_folder_waiting;
use folders::plan::zone_branch;
use gitio::{Git, Oid};
use oplog::{KillPidProbe, LockName};

use super::{folder_error_report, folder_made_report, folder_setup_for};
use crate::config::{origin_tip, Config};
use crate::context::{repository_error, repository_report};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, ExitCode, Report};
use crate::shell::ShellContext;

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
    let start = match start.map(|rev| (rev, git.rev_parse(rev))) {
        None => match origin_start(&git, zone, &config.origin_branch) {
            Ok(commit) => commit,
            Err(report) => return report,
        },
        Some((_, Ok(Some(commit)))) => Some(commit),
        Some((rev, Ok(None))) => return no_commit(rev),
        Some((_, Err(error))) => return failure_report(VERB, &error.to_string()),
    };
    let path = cwd.join(path);
    let key = op_key(context.args.key.as_deref(), "folder-zone", &path, &[]);
    let lock = LockName::Join(zone.to_string());
    locked_act(&git, &common, &lock, &key, &KillPidProbe, VERB, || {
        let setup = folder_setup_for(&git, path.clone(), config, &context.actor);
        let record = make_zone_folder_waiting(&setup, zone, paths, start.as_ref(), context.folders_wait)
            .map_err(|error| folder_error_report("zone", &error))?;
        Ok(folder_made_report("zone", &path, &record))
    })
    .unwrap_or_else(|report| report)
}

fn origin_start(git: &Git, zone: &str, origin_branch: &str) -> Result<Option<Oid>, Report> {
    let failure = |error: gitio::GitError| failure_report(VERB, &error.to_string());
    let Ok(branch) = zone_branch(zone) else { return Ok(None) };
    if git.read_ref(&format!("refs/heads/{branch}")).map_err(failure)?.is_some() {
        return Ok(None);
    }
    origin_tip(origin_branch, |rev| git.rev_parse(rev)).map_err(failure)
}

/// Exit 3 "refused": `rev` names no commit in the repository; nothing was made.
fn no_commit(rev: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("--start {rev} names no commit in this repository"), "nothing was made".to_string()],
        owner: None,
        next: "repeat with a --start that names a commit".to_string(),
        fields: Vec::new(),
    }
}
