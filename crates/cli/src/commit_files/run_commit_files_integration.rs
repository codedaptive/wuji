use std::path::{Path, PathBuf};

use gitio::Git;
use land::{CommitFilesAnswer, HookedCommitFilesCommitError};
use oplog::KillPidProbe;
use wuji_system::System;
use wuji_types::LockName;

use super::{commit_files_error_report, commit_files_report};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, hooked_commit_refusal_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "commit-files";
const NEXT: &str = "ccwuji publish --actor <name> pushes it with the batch; ccwuji back-out --actor <name> drops it with the batch";

pub(super) fn run_commit_files_integration(
    context: &ShellContext,
    config: &Config,
    top: &Path,
    paths: &[PathBuf],
    message: &str,
) -> Report {
    let git = Git::new(top);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let integration = &config.integration_branch;
    let integration_ref = format!("refs/heads/{integration}");
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let snapshot = snapshot::Snapshot::new(&git, &System);
    with_op_log(&git, &common, |log| {
        locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
            let old = match git.read_ref(&integration_ref) {
                Ok(Some(tip)) => tip,
                Ok(None) => return Err(failure_report(VERB, &format!("{integration_ref} does not exist"))),
                Err(_) => return Err(failure_report(VERB, &format!("git could not read {integration_ref}"))),
            };
            let refs = guard_refs_for(config);
            let committed =
                land::commit_files_with_commit_hooks(&git, log, &snapshot, &System, &refs, paths, message, &context.actor);
            Ok(match committed {
                Ok(CommitFilesAnswer::Committed { commit }) => {
                    commit_files_report(&integration_ref, &old, Some(&commit), paths, NEXT.to_string())
                }
                Ok(CommitFilesAnswer::Same) => {
                    commit_files_report(&integration_ref, &old, None, paths, NEXT.to_string())
                }
                Err(HookedCommitFilesCommitError::CommitFiles(error)) => commit_files_error_report(&error, integration),
                Err(HookedCommitFilesCommitError::Refused(refusal)) => hooked_commit_refusal_report(
                    VERB,
                    &refusal,
                    &format!(
                        "no commit was written; {integration_ref} did not move and the folder's index is as it was"
                    ),
                ),
            })
        })
    })
    .unwrap_or_else(|report| report)
}
