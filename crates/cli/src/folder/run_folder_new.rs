use std::path::Path;

use folders::make_checkout_folder_waiting;
use gitio::Git;
use verbs::config::Config;
use verbs::context::{repository_error, repository_report};
use verbs::lock::oplog_report;
use verbs::report::{failure_report, ExitCode, Report};
use wuji_api::{GitRefs, GitRepo, LogOps};
use wuji_types::FolderError;

use super::{checkout_made_report, folder_error_report, folder_setup_for, new_usage_report, request_folder_paths};
use crate::lock::folder_wait;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub fn run_folder_new(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    path: &Path,
    parent: &str,
    branch: &str,
    paths: &[String],
) -> Report {
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let (parent_ref, branch_ref) = (format!("refs/heads/{parent}"), format!("refs/heads/{branch}"));
    for (name, full) in [(parent, &parent_ref), (branch, &branch_ref)] {
        match git.check_ref_format(full) {
            Ok(true) => {}
            Ok(false) => return new_usage_report(format!("{name} is not a valid branch name")),
            Err(error) => return failure_report(VERB, &error.to_string()),
        }
    }
    if parent == branch {
        return Report {
            verb: VERB.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![format!("--parent and --branch name the same branch {branch}")],
            owner: None,
            next: "choose another --branch, then repeat".to_string(),
            fields: Vec::new(),
        };
    }
    let path = cwd.join(path);
    with_op_log(&git, &common, |log| {
        note_recovered(match log.recover() {
            Ok(records) => (Ok(()), records),
            Err(stop) => (Err(oplog_report(VERB, &stop.error)), stop.closed),
        })?;
        let start = git
            .read_ref(&parent_ref)
            .map_err(FolderError::Git)
            .and_then(|tip| tip.ok_or_else(|| FolderError::ParentMissing { parent: parent_ref.clone() }))
            .map_err(|error| folder_error_report("new", &error))?;
        let setup = folder_setup_for(&git, path.clone(), config, &context.actor);
        let paths = request_folder_paths(paths, config);
        let wait = folder_wait(context.folders_wait);
        let record = make_checkout_folder_waiting(&setup, log, &parent_ref, &branch_ref, &paths, &start, wait)
            .map_err(|error| not_made(&error, branch))?;
        Ok(checkout_made_report(&path, parent, branch, &record))
    })
    .unwrap_or_else(|report| report)
}

fn not_made(error: &FolderError, branch: &str) -> Report {
    let report = folder_error_report("new", error);
    match error {
        FolderError::BranchExists { .. } => Report {
            lines: vec![format!("{branch} already exists; Wuji makes a checkout only on a new branch")],
            next: "choose another --branch, then repeat".to_string(),
            ..report
        },
        _ => report,
    }
}
