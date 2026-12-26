//! run_backup: `ccwuji backup`, this host's in-flight refs pushed to its backup namespace on the remote, under the
//! land lock (land's backup). --key names the lock holder only, never passed to the op log.
//! No sibling test: it takes a real lock and runs git, the op log and land; backup_report_tests and
//! backup_error_report_tests cover its decisions.
//! The integration tests in crates/cli/tests/across_kits/bisect_backup/ cover it through the binary: backup.rs backup
//! then restore-backup round trip into a fresh clone; a second backup updates nothing; a remote hook refusing
//! refs/wuji-backup/ (Refused); guards.rs the land lock held by a live pid, exit 4, and without a config, exit 2.

use std::path::Path;

use gitio::Git;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_types::LockName;

use super::{backup_error_report, backup_report};
use crate::args::no_arguments_report;
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "backup";

pub fn run_backup(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before backup runs");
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
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            Ok(match land::backup(&git, log, &refs, &context.actor) {
                Ok(answer) => backup_report(&answer),
                Err(error) => backup_error_report(VERB, &error, &refs.remote),
            })
        }))
    })
    .unwrap_or_else(|report| report)
}
