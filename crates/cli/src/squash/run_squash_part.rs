//! run_squash_part: `ccwuji squash <zone> --fix <request>` or `--without <request>...`, part of a configured zone
//! squashed onto origin under the land lock, then the zone's join lock, since the zone may move.
//! --key names the lock holder only, never passed to the op log: repeat safety comes from land's answers (Same).
//! No sibling test: it takes real locks and runs git, the op log and land; squash_part_report_tests,
//! squash_part_refusal_report_tests and landing's squash_part_error_report_tests cover its decisions. The
//! integration tests crates/cli/tests/land_runs/run_squash_part_tests.rs cover it through the binary.

use std::path::Path;

use gitio::Git;
use land::SquashPart;
use oplog::{KillPidProbe, LockName};

use super::squash_part_report;
use crate::guard::guard_refs_for;
use crate::landing::squash_part_error_report;
use crate::lock::locked_pair_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "squash";

/// Under `land`, then `join-<zone>`, after recover (locked_pair_act), keyed by --key or op_key("squash", the common
/// dir): land's squash_part_with_commit_hooks of `part` of `zone` onto the config's origin branch as the context's
/// actor with `message`, reported by squash_part_report or, when it fails, squash_part_error_report.
pub fn run_squash_part(
    context: &ShellContext,
    cwd: &Path,
    zone: &str,
    message: Option<&str>,
    part: &SquashPart,
) -> Report {
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before squash runs");
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let join = LockName::Join(zone.to_string());
    locked_pair_act(&git, &common, &LockName::Land, &join, &key, &KillPidProbe, VERB, || {
        let refs = guard_refs_for(config);
        Ok(match land::squash_part_with_commit_hooks(&git, &refs, zone, part, &context.actor, message) {
            Ok(answer) => squash_part_report(zone, part, &answer),
            Err(error) => squash_part_error_report(VERB, &error),
        })
    })
    .unwrap_or_else(|report| report)
}
