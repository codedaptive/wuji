use std::path::Path;

use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::{land_checked, parse_land_args};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::integration_folder::{finish_stopped_move, note_finished_move};
use crate::landing::with_no_evidence_required;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

pub(super) const VERB: &str = "land";

pub fn run_land(context: &ShellContext, cwd: &Path) -> Report {
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before land runs");
    };
    with_no_evidence_required(locked_land(context, config, cwd), config.evidence.as_ref())
}

fn locked_land(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_land_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = guard_refs_for(config);
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = match &words.resolution {
        Some(resolution) => format!("ccwuji land {} --resolution {resolution} --actor <name>", words.commit),
        None => format!("ccwuji land {} --actor <name>", words.commit),
    };
    with_op_log(&git, &common, |log| {
        locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
            let integration = &refs.integration_branch;
            let finished =
                finish_stopped_move(&git, log, config, &common, VERB, integration, &context.actor, &repeat, context.folders_wait)?;
            land_checked(&git, log, &common, &refs, &words, &context.actor, &repeat, config, context.folders_wait)
                .map(|report| note_finished_move(report, finished.as_ref()))
                .map_err(|report| note_finished_move(report, finished.as_ref()))
        })
    })
    .unwrap_or_else(|report| report)
}
