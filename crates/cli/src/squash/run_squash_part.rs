//! run_squash_part: `ccwuji squash <zone> --fix <request>` or `--without <request>...`, part of a configured zone
//! squashed onto origin under the land lock, then the zone's join lock, since the zone may move, each conflicted
//! path the config's `receipts` list matches settled; a zone paused in its zone folder is refused, exit 3.
//! --key names the lock holder only, never passed to the op log: repeat safety comes from land's answers (Same).
//! No sibling test: it takes real locks and runs git, the op log and land; squash_part_report_tests,
//! squash_part_refusal_report_tests, with_receipts_tests, with_settled_tests and landing's
//! squash_part_error_report_tests cover its decisions. The integration tests
//! crates/cli/tests/land_runs/run_squash_part_tests.rs cover it through the binary.

use std::path::Path;

use gitio::Git;
use join::Settled;
use land::{SquashPart, SquashPartAnswer};
use oplog::LockName;

use super::squash_part_report;
use crate::config::with_receipts;
use crate::guard::guard_refs_for;
use crate::landing::squash_part_error_report;
use crate::lock::locked_pair_act;
use crate::opkey::op_key;
use crate::report::{failure_report, with_settled, Report};
use crate::shell::ShellContext;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "squash";

/// Under `land`, then `join-<zone>`, after recover (locked_pair_act), keyed by --key or op_key("squash", the common
/// dir): a zone paused in its zone folder refused (refuse_if_paused, next `cd <folder>, then ccwuji resolve --actor
/// <name>`), else land's squash_part_with_commit_hooks_settling of `part` of `zone` onto the config's origin branch as
/// the context's actor with `message` and the config's receipts (with_receipts), reported by squash_part_report with
/// the settled paths (with_settled, onto "the reordered zone tip, then origin" for a Reordered answer, whose reorder
/// settles before its squash; "origin" otherwise) or, when it fails, squash_part_error_report.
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
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let join = LockName::Join(zone.to_string());
    locked_pair_act(&git, &common, &LockName::Land, &join, &key, context.join_wait(), VERB, || {
        refuse_if_paused(&git, VERB, zone, "nothing was squashed and no ref moved")?;
        let refs = guard_refs_for(config);
        let squashed = with_receipts(config, |receipts| {
            land::squash_part_with_commit_hooks_settling(&git, &refs, zone, part, &context.actor, message, receipts)
        });
        Ok(match squashed {
            Ok(Settled { answer, settled }) => {
                let onto = match answer {
                    SquashPartAnswer::Reordered { .. } => "the reordered zone tip, then origin",
                    _ => "origin",
                };
                with_settled(squash_part_report(zone, part, &answer), &settled, onto)
            }
            Err(error) => squash_part_error_report(VERB, &error),
        })
    })
    .unwrap_or_else(|report| report)
}
