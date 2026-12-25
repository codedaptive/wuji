use std::path::Path;

use gitio::Git;
use land::{check_chain, check_hooks_path, guard_chain_status, guard_install_chained, guard_status, read_guard_file};
use oplog::KillPidProbe;
use wuji_system::System;
use wuji_types::LockName;

use super::{
    chain_report, guard_error_report, guard_in_place, guard_installed_report, guard_refs_for, hooks_path_report,
    install_outcome, with_chain,
};
use crate::config::Config;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::path::{file_has_marker, first_on_path, path_warning_for, WUJI_MARKER};
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "guard";

pub fn run_guard_install(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    chain: Option<&str>,
    protect: Option<&[String]>,
) -> Report {
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    if let Err(error) = check_hooks_path(&git) {
        return hooks_path_report(&error, &common);
    }
    if let Err(error) = chain.map_or(Ok(()), |chain| check_chain(&git, &System, chain)) {
        return chain_report(&error);
    }
    let refs = guard_refs_for(config);
    let key = op_key(context.args.key.as_deref(), "guard-install", &common, &[]);
    let installed = locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let list = match protect {
            Some(names) => names.to_vec(),
            None => read_guard_file(&git, &System).ok().flatten().map(|file| file.protected).unwrap_or_default(),
        };
        let already = guard_status(&git, &System)
            .is_ok_and(|state| guard_in_place(&state, &refs) && state.protected == list)
            && guard_chain_status(&git, &System)
                .is_ok_and(|found| found.chain.as_deref() == chain && found.unrun.is_empty());
        guard_install_chained(&git, &System, &refs, chain, &list).map_err(|error| guard_error_report(&error))?;
        let state = guard_status(&git, &System).map_err(|error| guard_error_report(&error))?;
        let chain_state = guard_chain_status(&git, &System).map_err(|error| guard_error_report(&error))?;
        Ok(with_chain(guard_installed_report(already, &state), &chain_state))
    });
    let warning = path_warning_for(
        std::env::current_exe().ok().as_deref(),
        first_on_path("ccwuji", std::env::var_os("PATH").as_deref(), cwd).as_deref(),
        &|path| path.canonicalize().ok(),
        &|path| file_has_marker(path, &WUJI_MARKER),
    );
    install_outcome(installed, warning)
}
