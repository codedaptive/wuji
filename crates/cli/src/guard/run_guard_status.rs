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
use oplog::{KillPidProbe, LockName};

use super::{guard_error_report, guard_refs_for, guard_state_report, with_chain};
use crate::config::Config;
use crate::landing::with_no_evidence_required;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "guard";

/// Under the land lock after recover (locked_act), keyed by --key or op_key("guard-status", the common dir): land's
/// guard_status, reported against the config's branches and the common dir (guard_state_report), and guard_chain_status, the chain and
/// its unrun hooks named on that report (with_chain); either failing is guard_error_report. Writes nothing of the
/// guard's. Every
/// answer, lock and git refusals included, ends with the "no evidence required" line when the config's rule has both
/// lists empty (with_no_evidence_required).
pub fn run_guard_status(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let git = Git::new(cwd);
    let report = match git.common_dir() {
        Ok(common) => {
            let key = op_key(context.args.key.as_deref(), "guard-status", &common, &[]);
            locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
                let state = guard_status(&git).map_err(|error| guard_error_report(&error))?;
                let chain_state = guard_chain_status(&git).map_err(|error| guard_error_report(&error))?;
                Ok(with_chain(guard_state_report(&state, &guard_refs_for(config), &common), &chain_state))
            })
            .unwrap_or_else(|report| report)
        }
        Err(_) => failure_report(VERB, "git could not name the repository's common dir"),
    };
    with_no_evidence_required(report, config.evidence.as_ref())
}
