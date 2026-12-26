//! run_commit_files: `ccwuji commit-files <path>... [--message <text>]`, named paths of the folder it runs in committed
//! onto the branch that folder stands for: integration in the integration folder (run_commit_files_integration),
//! zone/<zone> in a zone folder (run_commit_files_zone). The folder's other changes are left as they are.
//! No sibling test: it runs git and reads the folder record; parse_commit_files_args_tests,
//! default_commit_message_tests and commit_files_folder_refusal_tests cover its decisions. The integration tests
//! crates/cli/tests/folder_runs/run_commit_files_tests.rs (a zone folder committed, repeated as same and refused off
//! its tip; a request folder refused), crates/cli/tests/land_runs/run_commit_files_tests.rs (the integration folder
//! after a landing, published with it; without a landing, refused) and
//! crates/cli/tests/land_runs/run_commit_files_hooks_tests.rs (the integration folder's hooks: a refusing pre-commit
//! or commit-msg is exit 3 with integration unmoved, a commit-msg rewrite is the committed message, and Same runs no
//! hook) cover it through the binary.

use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::context::{context_report, read_folder_context, repository_error, repository_report, ContextError};
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;

use super::run_commit_files_integration::run_commit_files_integration;
use super::run_commit_files_zone::run_commit_files_zone;
use super::{commit_files_folder_refusal, default_commit_message, parse_commit_files_args};
use crate::integration_folder::integration_folder;
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "commit-files";

pub fn run_commit_files(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let (paths, message) = match parse_commit_files_args(&args.rest) {
        Ok(parsed) => parsed,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before commit-files runs");
    };
    let integration = match config.require_integration_branch(VERB) {
        Ok(branch) => branch,
        Err(refusal) => return refusal,
    };
    let message = message.unwrap_or_else(|| default_commit_message(&paths));
    let git = Git::new(cwd);
    let top = match git.toplevel() {
        Ok(top) => top,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    match integration_folder(&git, integration) {
        Ok(Some(folder)) if same_path(&folder, &top) => {
            return run_commit_files_integration(context, config, &top, &paths, &message);
        }
        Ok(_) => {}
        Err(reason) => return failure_report(VERB, &reason),
    }
    let read = git.common_dir().map_err(ContextError::Git).and_then(|common| {
        with_op_log(&git, &common, |log| {
            read_folder_context(&git, &::folders::Folders::new(&git, log, &System), cwd)
        })
    });
    let folder = match read {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let refusal = record_for_verb(VERB, &folder)
        .map_or_else(Some, |record| commit_files_folder_refusal(&folder.toplevel, &record.kind));
    if let Some(refusal) = refusal {
        return refusal;
    }
    run_commit_files_zone(context, &folder, &paths, &message)
}

/// Whether both paths canonicalize to the same path; git's worktree list and rev-parse may name one folder through
/// different links (/var and /private/var on macOS). A path that cannot be canonicalized is the same as none.
fn same_path(one: &Path, other: &Path) -> bool {
    one.canonicalize().ok().zip(other.canonicalize().ok()).is_some_and(|(one, other)| one == other)
}
