use std::fs;
use std::path::Path;

use gitio::Git;

use super::{
    failed, no_config_report, parse_uninit_args, read_anything_left, read_uninit_facts, remove_uninit,
    uninit_findings, uninit_refusal_report, uninit_removed_report,
};
use crate::args::{usage_report, UsageError};
use crate::config::read_config;
use crate::lock::locked_uninit_act;
use crate::opkey::op_key;
use crate::report::Report;
use crate::shell::ShellContext;

const VERB: &str = "uninit";

pub fn run_uninit(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Err(reason) = parse_uninit_args(&args.rest, args.dash_dash) {
        return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json });
    }
    match run(context, &Git::new(cwd)) {
        Ok(report) | Err(report) => report,
    }
}

fn run(context: &ShellContext, git: &Git) -> Result<Report, Report> {
    let common = git.common_dir().map_err(failed)?;
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let config = read_config(&common).map_err(|error| failed(error.reason))?;
    let state = common.join("wuji");
    let wait = context.folders_wait;
    let Some(mut config) = config else {
        let exists = state.try_exists().map_err(failed)?;
        let left = locked_uninit_act(git, &common, &[], &key, wait, context.join_wait(), VERB, || {
            read_anything_left(git)
        })?;
        if !left || !exists {
            remove_empty_state(&state)?;
        }
        return Ok(no_config_report(left));
    };
    crate::config::read_merge_toml(&common, &mut config).map_err(|error| failed(error.reason))?;
    let git = &git.clone().with_merge_rules(config.merge_rules());
    let zones: Vec<_> = config.zones.keys().cloned().collect();
    let removal = locked_uninit_act(git, &common, &zones, &key, wait, config.join_wait(), VERB, || {
        let findings = uninit_findings(&read_uninit_facts(git, &config, &context.actor)?);
        if !findings.is_empty() {
            return Err(uninit_refusal_report(&findings));
        }
        remove_uninit(git, &common, &context.actor, &config.remote, wait)
    })?;
    remove_empty_state(&state)?;
    Ok(uninit_removed_report(&removal))
}

fn remove_empty_state(state: &Path) -> Result<(), Report> {
    use std::io::ErrorKind;

    for path in [state.join("locks").as_path(), state] {
        match fs::remove_dir(path) {
            Ok(()) => {}
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => {}
            Err(error) => return Err(failed(format!("could not remove {}: {error}", path.display()))),
        }
    }
    Ok(())
}
