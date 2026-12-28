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
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "guard";

pub fn run_guard_status(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let git = Git::new(cwd);
    match git.common_dir() {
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
    }
}
