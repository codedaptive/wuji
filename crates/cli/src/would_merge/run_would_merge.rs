use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::{with_receipts, Config};
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, with_settled, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{LandRefs, LockName, Settled, Squash};

use super::{parse_would_merge_args, would_merge_queries, would_merge_report, would_merge_with_report};
use crate::guard::guard_refs_for;
use crate::landing::{land_error_report, resolve_squash, squash_error_report, SquashName};
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::savings::with_counted_savings;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "would-merge";

pub fn run_would_merge(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before would-merge runs");
    };
    let words = match parse_would_merge_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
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
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        let join = ::join::Join::new(&git, log, &System);
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let squash = resolve_squash(&git, VERB, &words.squash)?;
            if !words.with.is_empty() {
                return with_answer(&git, &join, config, &refs, &squash, &words.with);
            }
            let merged =
                with_receipts(config, |receipts| land::would_merge_settling(&git, &join, &refs, &squash, receipts));
            Ok(match merged {
                Ok(Settled { answer, settled }) => with_counted_savings(
                    with_settled(would_merge_report(&squash, &answer), &settled, "integration"),
                    &would_merge_queries(&refs.integration_branch, &squash.commit),
                    &|query| git.output_chars(cwd, query),
                ),
                Err(error) => squash_error_report(VERB, &error),
            })
        }))
    })
    .unwrap_or_else(|report| report)
}

fn with_answer(
    git: &Git,
    join: &::join::Join<'_, Git, oplog::Log<'_, Git>>,
    config: &Config,
    refs: &LandRefs,
    squash: &Squash,
    names: &[SquashName],
) -> Result<Report, Report> {
    let with = names.iter().map(|name| resolve_squash(git, VERB, name)).collect::<Result<Vec<_>, _>>()?;
    let merged =
        with_receipts(config, |receipts| land::would_merge_with_settling(git, join, refs, squash, &with, receipts));
    Ok(match merged {
        Ok(Settled { answer, settled }) => with_settled(
            would_merge_with_report(squash, &with, &answer),
            &settled,
            "integration, then each step's result",
        ),
        Err(error) => land_error_report(VERB, &error, &refs.integration_branch),
    })
}
