//! run_publish: `ccwuji publish [--no-push] [--catch-up]`, the landing on integration put on the local origin branch
//! under the land lock, pushed to the remote's origin branch first unless --no-push (land
//! publish_with_push_judged_recorded, under the config's evidence rule, through publish_batch; exit 3 when origin
//! moved, saying land again, when the rule refused, or when the remote's origin branch is behind the local one or
//! diverged from it, nothing pushed or moved; exit 5 PushNotRecorded when the push ran but the op log did not record
//! it, next a plain publish).
//! --catch-up lets a behind remote be caught up by this publish's push. With --no-push the remote is never read and
//! nothing is fetched; origin moved means the local origin branch moved. On OriginMoved the integration folder moves
//! with integration onto the found origin, as back-out moves it. --key names the lock holder only, never passed to the
//! op log; repeat safety comes from land's answers (a push-on repeat settles a push intent) and from the stopped-move
//! finish: before land's call, finish_stopped_move moves an integration folder a stopped run left on the old commit
//! onto integration's tip, so a plain repeat after a kill finishes the move even when land answers NothingToPublish. A
//! refused folder move is finished by a repeat when the folder was cleared as the refusal says (paths moved out or put
//! back to the index copy, the index left as it is); a clear that resets the index to HEAD (the folder's HEAD is
//! already the branch's new commit) leaves no stall for the repeat to see, and the folder's files are then their
//! owner's to bring to HEAD, unreported. The repeat a refused move names keeps --no-push when it was given, and is a
//! plain publish otherwise.
//! No sibling test: it takes a real lock and runs git, the op log and land; parse_publish_args_tests,
//! publish_report_tests, remote_stand_report_tests, note_finished_move_tests and landing's publish_error_report_tests,
//! publish_recorded_error_report_tests, remote_stand_refusal_tests, evidence_refusal_report_tests and
//! with_no_evidence_required_tests cover its decisions. The integration tests
//! crates/cli/tests/land_runs/run_publish_tests.rs, run_publish_no_push_tests.rs, run_publish_catch_up_tests.rs and
//! run_publish_not_recorded_tests.rs cover it through the binary; crates/cli/tests/land_runs/land_flow/landing.rs
//! covers the land lock held by a live pid (exit 4), land_flow/killed.rs the stopped-move finish (a kill after land's
//! op and before the folder move, then a plain repeat moves the folder from the op's old value to the tip and the
//! report's first line says so) and land_flow/stopped.rs a staged edit in the integration folder (no move, the verb
//! goes on); land_flow/batch.rs the next naming `ccwuji after-publish` for each zone of a batch, in landing order.
//! crates/cli/tests/land_runs/land_flow/evidence_publish.rs covers the evidence answers on both forms: no-evidence-rule
//! and evidence-missing with nothing pushed and `pushed` false, published once recorded with the evidence refs on the
//! remote, and origin-unevidenced (push on) with the local origin unmoved; land_flow/no_evidence_required.rs the "no
//! evidence required" line; land_flow/no_integration.rs a missing integration branch refused (exit 3) with nothing
//! moved.
//! Integration tests to write (not written here): without a config, exit 2, next ccwuji init (land_flow/landing.rs
//! covers it for land and would-merge only); the PublishError texts through a real remote (PushRefused by a
//! remote hook, RemoteMissing, a PushIntent already done).

use std::path::Path;

use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{parse_publish_args, publish_batch};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::integration_folder::{finish_stopped_move, note_finished_move};
use crate::landing::{with_no_evidence_required, PUBLISH_AGAIN};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "publish";
/// The same command run again, which a refused integration folder move's next ends with: push on (a plain publish,
/// whether or not --catch-up was given).
const REPEAT: &str = PUBLISH_AGAIN;
/// The same under --no-push.
const REPEAT_NO_PUSH: &str = "ccwuji publish --no-push --actor <name>";

/// Every answer once the config is loaded ends with the "no evidence required" line when its rule has both lists
/// empty (with_no_evidence_required). Words parse_publish_args refuses are publish's usage report, exit 2, before the
/// verb runs git. Then, under the land lock after recover (locked_act), keyed by --key or op_key("publish", the
/// common dir): first a stopped integration folder move is finished (finish_stopped_move), then publish_batch runs
/// land's publish_with_push_judged_recorded as the context's actor under the config's rule, push off under --no-push
/// and catch-up on under --catch-up, and reports its answer. A finished stopped move is the first line of every report
/// after it, refusals included (note_finished_move).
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
    let refs = guard_refs_for(config);
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = if words.push { REPEAT } else { REPEAT_NO_PUSH };
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let integration = &config.integration_branch;
        let finished =
            finish_stopped_move(&git, config, &common, VERB, integration, &context.actor, repeat, context.folders_wait)?;
        publish_batch(&git, &refs, &context.actor, words, repeat, config, context.folders_wait)
            .map(|report| note_finished_move(report, finished.as_ref()))
            .map_err(|report| note_finished_move(report, finished.as_ref()))
    })
    .unwrap_or_else(|report| report)
}
