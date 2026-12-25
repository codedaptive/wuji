//! run_log: `ccwuji log [--ref <r>] [--actor <a>] [--key <k>]`, the read-only verb that lists the op log's records.
//! It runs git for the common dir and reads the op log file; log_filters_tests,
//! matching_records_tests, log_lines_tests and log_report_tests cover its decisions, run_log_tests its usage refusals
//! before any read, and the integration test crates/cli/tests/log_restore_runs/run_log_tests.rs, for one op in a
//! real log, the plain listing with no "records" lines and the --json "records" line, for a line with no values or
//! remote mark and for one carrying both. The integration test crates/cli/tests/log_restore_runs/run_git_floor_tests.rs,
//! ccwuji_log_outside_a_repository_is_usage_not_a_repository, covers it run outside any git repository: a usage error,
//! exit 2, outcome "not-a-repository". Integration tests to write (not written here), with the ccwuji binary as a
//! child process in a throwaway repository with ops in its log (tests running real git set
//! GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - a real log read with each filter (--ref, --actor, --key) lists the matching ops, and with two filters their AND;
//! - with no filter it lists every op; a filter nothing matches is exit 0, outcome empty;
//! - with several ops in the log, --json "records" are the log's own lines for those ops, byte for byte;
//! - log writes nothing: refs, the op log and the lock folder are unchanged after it.

use std::path::Path;

use gitio::Git;
use wuji_api::{GitRepo, LogOps};
use wuji_types::OpRecord;

use super::{encoded_records, log_filters, log_report, matching_records};
use verbs::args::{usage_report, UsageError};
use verbs::context::{repository_error, repository_report};
use verbs::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

pub fn run_log(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let filters = match log_filters(&args.rest, args.key.as_deref(), args.actor.as_deref()) {
        Ok(filters) => filters,
        Err(reason) => return usage_report(&UsageError { verb: Some("log".to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report("log", &repository_error(cwd, error)),
    };
    match with_op_log(&git, &common, |log| log.read_marked_log()) {
        Ok(log) => {
            let marked = matching_records(&log.records, &filters);
            let records: Vec<&OpRecord> = marked.iter().map(|m| &m.record).collect();
            log_report(&records, encoded_records(&marked, args.json))
        }
        Err(error) => failure_report("log", &error.to_string()),
    }
}
