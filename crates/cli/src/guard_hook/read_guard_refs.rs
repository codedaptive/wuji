//! read_guard_refs: the branches guard.json protects, read first by `ccwuji guard-hook` for every hook name.
//! No unit test: it runs git and reads guard.json. crates/cli/tests/guard_runs/guard.rs covers it with the built
//! binary in a throwaway repository: guard.json missing while the hooks run fails closed with exit 2, outcome
//! "no-guard-config"; a guard.json that is not a guard config fails closed with exit 2, outcome "bad-config", naming
//! the file.

use std::path::Path;

use gitio::Git;
use land::{read_guard_config, GuardError, GuardVerdict, LandRefs};

use super::guard_hook_report;
use crate::report::{failure_report, ExitCode, Report};

const VERB: &str = "guard-hook";
const INSTALLER: &str = "the harness that installs the guard";

/// The branches guard.json protects. Missing while its hooks run ("no-guard-config"), or not a guard config
/// ("bad-config"): exit 2 with the installer as owner and next `ccwuji guard install --actor <name>` (after mending or
/// removing guard.json by hand when it is not a guard config). Any other failure to read it: failure_report.
pub fn read_guard_refs(git: &Git, common: &Path) -> Result<LandRefs, Report> {
    match read_guard_config(git) {
        Ok(Some(refs)) => Ok(refs),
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

/// guard.json missing or not a guard config: rendered as guard_hook_report renders a refusal (lines, the installer
/// as owner, next), but exit Usage (configuration) under its own outcome.
fn misconfigured(outcome: &str, why: String, next: &str) -> Report {
    let refusal = GuardVerdict::Refuse { why, owner: INSTALLER.to_string(), next: next.to_string() };
    Report { exit: ExitCode::Usage, outcome: outcome.into(), ..guard_hook_report(&refusal) }
}
