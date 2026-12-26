//! run_restore_backup: `ccwuji restore-backup <host>`, a host's backup on the remote brought back into the local
//! store, under the land lock (land's restore_backup). A local ref at another commit than its backup is
//! listed, never moved. --key names the lock holder only, never passed to the op log.
//! No sibling test: it takes a real lock and runs git, the op log and land;
//! parse_restore_backup_args_tests, restore_backup_report_tests and backup_error_report_tests cover its decisions.
//! The integration tests in crates/cli/tests/across_kits/bisect_backup/ cover it through the binary: backup.rs backup
//! then restore-backup round trip into a fresh clone; restore-backup with a local ref at another commit (Differs,
//! left as it is); restore-backup of a host with no backup; guards.rs the land lock held by a live pid, exit 4, and
//! without a config, exit 2.

use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_types::LockName;

use super::{backup_error_report, parse_restore_backup_args, restore_backup_report};
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "restore-backup";

pub fn run_restore_backup(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let host = match parse_restore_backup_args(&args.rest) {
        Ok(host) => host,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(
            VERB,
            "no config for a verb that needs it; the shell loads it before restore-backup runs",
        );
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
            Ok(match land::restore_backup(&git, log, &refs, &host, &context.actor) {
                Ok(restored) => restore_backup_report(&host, &restored),
                Err(error) => backup_error_report(VERB, &error, &refs.remote),
            })
        }))
    })
    .unwrap_or_else(|report| report)
}
