use std::path::Path;

use gitio::Git;
use land::read_guard_file;
use wuji_system::System;
use wuji_types::{GuardError, GuardFile, GuardVerdict};

use super::guard_hook_report;
use verbs::report::{failure_report, ExitCode, Report};

const VERB: &str = "guard-hook";
const INSTALLER: &str = "the harness that installs the guard";

pub fn read_guard_refs(git: &Git, common: &Path) -> Result<GuardFile, Report> {
    match read_guard_file(git, &System) {
        Ok(Some(file)) => Ok(file),
        Ok(None) => Err(misconfigured(
            "no-guard-config",
            format!(
                "the guard's hooks ran but its config guard.json is missing from {}, so no move can be checked and \
                 the guard fails closed",
                common.join("wuji").display()
            ),
            "ccwuji guard install --actor <name>",
        )),
        Err(error @ GuardError::BadConfig { .. }) => Err(misconfigured(
            "bad-config",
            error.to_string(),
            "mend or remove guard.json by hand, then ccwuji guard install --actor <name>",
        )),
        Err(error) => Err(failure_report(VERB, &error.to_string())),
    }
}

fn misconfigured(outcome: &str, why: String, next: &str) -> Report {
    let refusal = GuardVerdict::Refuse { why, owner: INSTALLER.to_string(), next: next.to_string() };
    Report { exit: ExitCode::Usage, outcome: outcome.into(), ..guard_hook_report(&refusal) }
}
