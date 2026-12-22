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
