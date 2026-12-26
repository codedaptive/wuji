use std::path::Path;

use gitio::Git;
use verbs::config::with_receipts;
use verbs::folder_records::read_request_record;
use verbs::lock::locked_pair_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, next_word, with_settled, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{landing_name, request_branch, LockName, Settled};

use super::squash_request_report;
use crate::guard::guard_refs_for;
use crate::landing::{landing_refusal, squash_request_error_report};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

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
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    let join_lock = LockName::Join(zone.to_string());
    with_op_log(&git, &common, |log| {
        let join = ::join::Join::new(&git, log, &System);
        note_recovered(locked_pair_act(log, &LockName::Land, &join_lock, &key, context.join_wait(), &wait_notice, VERB, || {
            let folders = ::folders::Folders::new(&git, log, &System);
            refuse_if_paused(&git, &folders, &System, VERB, zone, "nothing was squashed and no ref moved")?;
            let record =
                read_request_record(&git, &folders, zone, request).map_err(|what| failure_report(VERB, &what))?;
            let Some(record) = record else {
                return Err(not_a_request(zone, request));
            };
            let branch = request_branch(zone, request).map_err(|error| failure_report(VERB, &error.reason))?;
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
        }))
    })
    .unwrap_or_else(|report| report)
}

fn not_a_request(zone: &str, request: &str) -> Report {
    let label = landing_name(zone, Some(request));
    landing_refusal(
        VERB,
        vec![format!("{label} is not a request of zone {zone}"), "nothing moved".to_string()],
        "the harness that makes Wuji folders",
        format!("name a request of zone {zone}: ccwuji squash {} --only <request> --actor <name>", next_word(zone)),
    )
}
