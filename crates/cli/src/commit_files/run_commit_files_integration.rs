use std::path::{Path, PathBuf};

use gitio::Git;
use verbs::config::Config;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, hooked_commit_refusal_report, Report};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{CommitFilesAnswer, HookedCommitFilesCommitError, LockName};

use super::{commit_files_error_report, commit_files_report};
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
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
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let integration = &refs.integration_branch;
    let integration_ref = format!("refs/heads/{integration}");
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        let snapshot = snapshot::Snapshot::new(&git, log, &System, &System);
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let old = match git.read_ref(&integration_ref) {
                Ok(Some(tip)) => tip,
                Ok(None) => return Err(failure_report(VERB, &format!("{integration_ref} does not exist"))),
                Err(_) => return Err(failure_report(VERB, &format!("git could not read {integration_ref}"))),
            };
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
        }))
    })
    .unwrap_or_else(|report| report)
}
