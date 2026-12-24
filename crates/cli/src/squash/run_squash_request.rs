use std::path::Path;

use folders::plan::request_branch;
use gitio::Git;
use oplog::LockName;
use wuji_system::System;
use wuji_types::Settled;

use super::squash_request_report;
use crate::config::with_receipts;
use crate::folder_records::read_request_record;
use crate::guard::guard_refs_for;
use crate::landing::{landing_refusal, squash_request_error_report};
use crate::lock::locked_pair_act;
use crate::opkey::op_key;
use crate::report::{failure_report, next_word, with_settled, Report};
use crate::shell::ShellContext;
use crate::with_op_log;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "squash";

pub fn run_squash_request(
    context: &ShellContext,
    cwd: &Path,
    zone: &str,
    message: Option<&str>,
    request: &str,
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
    let join_lock = LockName::Join(zone.to_string());
    let join = ::join::Join::new(&git, &System);
    with_op_log(&git, &common, |log| {
        locked_pair_act(&git, &common, &LockName::Land, &join_lock, &key, context.join_wait(), VERB, || {
            refuse_if_paused(&git, VERB, zone, "nothing was squashed and no ref moved")?;
            let record = read_request_record(&git, zone, request).map_err(|what| failure_report(VERB, &what))?;
            let Some(record) = record else {
                return Err(not_a_request(zone, request));
            };
            let branch = request_branch(zone, request).map_err(|error| failure_report(VERB, &error.reason))?;
            let refs = guard_refs_for(config);
            let squashed = with_receipts(config, |receipts| {
                land::squash_request_with_commit_hooks(
                    &git,
                    log,
                    &join,
                    &System,
                    &refs,
                    zone,
                    request,
                    &format!("refs/heads/{branch}"),
                    Some(&record.base),
                    &context.actor,
                    message,
                    receipts,
                )
            });
            Ok(match squashed {
                Ok(Settled { answer, settled }) => {
                    with_settled(squash_request_report(zone, request, &answer), &settled, "origin")
                }
                Err(error) => squash_request_error_report(VERB, zone, request, &error),
            })
        })
    })
    .unwrap_or_else(|report| report)
}

fn not_a_request(zone: &str, request: &str) -> Report {
    landing_refusal(
        VERB,
        vec![format!("{zone}/{request} is not a request of zone {zone}"), "nothing moved".to_string()],
        "the harness that makes Wuji folders",
        format!("name a request of zone {zone}: ccwuji squash {} --only <request> --actor <name>", next_word(zone)),
    )
}
