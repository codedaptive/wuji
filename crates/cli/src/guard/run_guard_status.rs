//! run_guard_status: `ccwuji guard status`, whether guard.json and both guard hooks are in place for the config's
//! branches, and the chain with the chain hooks no hook of Wuji's runs, read without writing.
//! No sibling test: it takes a real lock and runs git, the op log and land; guard_state_report_tests,
//! shared_status_report_tests (a hooks folder shared with other repositories), guard_error_report_tests, with_chain_tests and landing's with_no_evidence_required_tests cover its decisions.
//! crates/cli/tests/guard_runs/guard_chain.rs covers the chain through the binary: after a chained install the chain
//! is named with nothing unrun; a chain file added since is named unrun with the next to install it.
//! The integration test crates/cli/tests/guard_runs/run_guard_status_tests.rs covers it through the binary: an
//! untouched repository is
//! exit 0 "not-installed" with nothing written; after `ccwuji guard install` exit 0 "installed" naming the three
//! branches; a foreign reference-transaction exit 3 "foreign-hook" naming its path; a guard.json that is not a guard
//! config exit 2 "bad-config" naming the file; a guard.json for other branches than the config exit 0
//! "not-installed" naming both.
//! crates/cli/tests/guard_runs/guard_shared_hooks.rs covers the shared outcome through the binary: with
//! core.hooksPath set in the global config, exit 0 "shared-hooks-folder" with the shared object, whether or not the
//! guard's hooks are in the shared folder.
//! crates/cli/tests/land_runs/land_flow/no_evidence_required.rs covers the "no evidence required" line under a rule
//! with both lists empty.
//! Integration tests to write (not written here): the land lock held by a live pid, exit
//! 4 (oplog's locks); GuardError::Git in the cli's own words.

use std::path::Path;

use gitio::Git;
use land::{guard_chain_status, guard_status};
use verbs::config::Config;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::LockName;

use super::{guard_error_report, guard_refs_for, guard_state_report, with_chain};
use crate::landing::with_no_evidence_required;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "guard";

pub fn run_guard_status(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let git = Git::new(cwd);
    let report = match git.common_dir() {
        Ok(common) => {
            let key = op_key(context.args.key.as_deref(), "guard-status", &common, &[]);
            with_op_log(&git, &common, |log| {
                note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
                    let state = guard_status(&git, &System).map_err(|error| guard_error_report(&error))?;
                    let chain_state = guard_chain_status(&git, &System).map_err(|error| guard_error_report(&error))?;
                    let refs = guard_refs_for(config, VERB).ok();
                    Ok(with_chain(guard_state_report(&state, refs.as_ref(), &common), &chain_state))
                }))
            })
            .unwrap_or_else(|report| report)
        }
        Err(_) => failure_report(VERB, "git could not name the repository's common dir"),
    };
    with_no_evidence_required(report, config.evidence.as_ref())
}
