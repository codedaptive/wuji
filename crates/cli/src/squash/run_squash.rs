//! run_squash: `ccwuji squash <zone> [--message <text>]`, a configured zone's changes squashed onto origin as one commit
//! at refs/wuji/squash/<zone> under the land lock, then the zone's join lock, its message led by the caller's text
//! when one is given, with the repository's pre-commit and commit-msg hooks run on that commit, and each conflicted
//! path the config's `receipts` list matches settled to origin's side; a zone paused in its zone folder is refused,
//! exit 3.
//! With --fix or --without it runs run_squash_part instead, which takes the same two locks.
//! --key names the lock holder only, never passed to the op log: repeat safety comes from land's answers (Same).
//! No sibling test: it takes real locks and runs git, the op log and land; parse_squash_args_tests,
//! squash_report_tests, with_receipts_tests, with_settled_tests and landing's hooked_squash_error_report_tests and
//! squash_error_report_tests cover its decisions. The integration tests
//! crates/cli/tests/land_runs/run_squash_tests.rs (among them squash_hook_refusals_leave_squash_ref_unmoved),
//! run_squash_message_tests.rs and run_receipts_settling_tests.rs (squash_settles_receipt_to_origin) cover it through
//! the binary. across_kits/zone_pause/after_publish_pause.rs (squash_refuses_paused_zone): a paused zone refused
//! exit 3, no ref, folder or pause file changed.
//! Integration tests to write (not written here): the land lock held by a live pid,
//! exit 4; without a config, exit 2, next ccwuji init; the SquashError Git, Oplog, ChangeId, Trailers, OpFailed and
//! OpRepeated texts when git or the op log fails for real; the acceptance checks of squash.

use std::path::Path;

use gitio::Git;
use join::Settled;
use oplog::{KillPidProbe, LockName};

use super::{parse_squash_args, run_squash_part, squash_report, SquashArgs};
use crate::args::{usage_report, UsageError};
use crate::config::with_receipts;
use crate::guard::guard_refs_for;
use crate::landing::hooked_squash_error_report;
use crate::lock::locked_pair_act;
use crate::opkey::op_key;
use crate::report::{failure_report, with_settled, Report};
use crate::shell::ShellContext;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "squash";

/// The config's zone, the --message text and the --fix or --without part read by parse_squash_args (an Err is
/// squash's usage report, exit 2, before the verb runs git); with --fix or --without, run_squash_part's report;
/// otherwise, under the land lock, then `join-<zone>`, after recover (locked_pair_act), keyed by --key or
/// op_key("squash", the common dir): a zone paused in its zone folder refused (refuse_if_paused, next `cd <folder>,
/// then ccwuji resolve --actor <name>`), else land's squash_with_commit_hooks_settling of that zone onto the config's
/// origin branch as the context's actor with that text (none without --message) and the config's receipts (with_receipts),
/// the commit hooks run on the squash commit; reported by squash_report with the settled paths (with_settled, onto "origin") or, when refused,
/// hooked_squash_error_report: a refusing hook is exit 3 with the hook's name, exit code and output, and nothing
/// written.
pub fn run_squash(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before squash runs");
    };
    let SquashArgs { zone, message, part } = match parse_squash_args(&args.rest, config) {
        Ok(parsed) => parsed,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    if let Some(part) = &part {
        return run_squash_part(context, cwd, &zone, message.as_deref(), part);
    }
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let join = LockName::Join(zone.clone());
    locked_pair_act(&git, &common, &LockName::Land, &join, &key, &KillPidProbe, VERB, || {
        refuse_if_paused(&git, VERB, &zone, "nothing was squashed and no ref moved")?;
        let refs = guard_refs_for(config);
        let squashed = with_receipts(config, |receipts| {
            land::squash_with_commit_hooks_settling(&git, &refs, &zone, &context.actor, message.as_deref(), receipts)
        });
        Ok(match squashed {
            Ok(Settled { answer, settled }) => with_settled(squash_report(&zone, &answer), &settled, "origin"),
            Err(error) => hooked_squash_error_report(VERB, &error),
        })
    })
    .unwrap_or_else(|report| report)
}
