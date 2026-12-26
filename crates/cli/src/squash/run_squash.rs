use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::with_receipts;
use verbs::lock::locked_pair_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, with_settled, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{LockName, Settled};

use super::{parse_squash_args, run_squash_part, run_squash_request, squash_report, SquashArgs};
use crate::guard::guard_refs_for;
use crate::landing::hooked_squash_error_report;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "squash";

pub fn run_squash(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before squash runs");
    };
    let SquashArgs { zone, message, part, only } = match parse_squash_args(&args.rest, config) {
        Ok(parsed) => parsed,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    if let Some(request) = &only {
        return run_squash_request(context, cwd, &zone, message.as_deref(), request);
    }
    if let Some(part) = &part {
        return run_squash_part(context, cwd, &zone, message.as_deref(), part);
    }
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let join_lock = LockName::Join(zone.clone());
    with_op_log(&git, &common, |log| {
        let join = ::join::Join::new(&git, log, &System);
        note_recovered(locked_pair_act(log, &LockName::Land, &join_lock, &key, context.join_wait(), &wait_notice, VERB, || {
            let folders = ::folders::Folders::new(&git, log, &System);
            refuse_if_paused(&git, &folders, &System, VERB, &zone, "nothing was squashed and no ref moved")?;
            let squashed = with_receipts(config, |receipts| {
                let (actor, message) = (&context.actor, message.as_deref());
                land::squash_with_commit_hooks_settling(&git, log, &join, &refs, &zone, actor, message, receipts)
            });
            Ok(match squashed {
                Ok(Settled { answer, settled }) => with_settled(squash_report(&zone, &answer), &settled, "origin"),
                Err(error) => hooked_squash_error_report(VERB, &error),
            })
        }))
    })
    .unwrap_or_else(|report| report)
}
