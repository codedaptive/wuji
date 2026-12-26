use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::Config;
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_types::LockName;

use super::{parse_publish_args, publish_batch};
use crate::guard::guard_refs_for;
use crate::integration_folder::{finish_stopped_move, note_finished_move};
use crate::landing::{with_no_evidence_required, PUBLISH_AGAIN};
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "publish";
/// The same command run again, which a refused integration folder move's next ends with: push on (a plain publish,
/// whether or not --catch-up was given).
const REPEAT: &str = PUBLISH_AGAIN;
/// The same under --no-push.
const REPEAT_NO_PUSH: &str = "ccwuji publish --no-push --actor <name>";

pub fn run_publish(context: &ShellContext, cwd: &Path) -> Report {
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before publish runs");
    };
    with_no_evidence_required(locked_publish(context, config, cwd), config.evidence.as_ref())
}

fn locked_publish(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_publish_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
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
    let repeat = if words.push { REPEAT } else { REPEAT_NO_PUSH };
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let integration = &refs.integration_branch;
            let finished =
                finish_stopped_move(&git, log, config, &common, VERB, integration, &context.actor, repeat, context.folders_wait)?;
            publish_batch(&git, log, &refs, &context.actor, words, repeat, config, context.folders_wait)
                .map(|report| note_finished_move(report, finished.as_ref()))
                .map_err(|report| note_finished_move(report, finished.as_ref()))
        }))
    })
    .unwrap_or_else(|report| report)
}
