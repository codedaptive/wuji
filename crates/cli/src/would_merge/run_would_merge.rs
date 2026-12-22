use std::path::Path;

use gitio::Git;
use join::Settled;
use land::Squash;
use oplog::{KillPidProbe, LockName};

use super::{parse_would_merge_args, would_merge_queries, would_merge_report, would_merge_with_report};
use crate::args::{usage_report, UsageError};
use crate::config::{with_receipts, Config};
use crate::guard::guard_refs_for;
use crate::landing::{land_error_report, resolve_squash, squash_error_report, SquashName};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, with_settled, Report};
use crate::savings::with_counted_savings;
use crate::shell::ShellContext;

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
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let squash = resolve_squash(&git, VERB, &words.squash)?;
        if !words.with.is_empty() {
            return with_answer(&git, config, &squash, &words.with);
        }
        let refs = guard_refs_for(config);
        let merged = with_receipts(config, |receipts| land::would_merge_settling(&git, &refs, &squash, receipts));
        Ok(match merged {
            Ok(Settled { answer, settled }) => with_counted_savings(
                with_settled(would_merge_report(&squash, &answer), &settled, "integration"),
                &would_merge_queries(&config.integration_branch, &squash.commit),
                &|query| git.output_chars(cwd, query),
            ),
            Err(error) => squash_error_report(VERB, &error),
        })
    })
    .unwrap_or_else(|report| report)
}

/// The --with form, inside the lock: each name read by resolve_squash in order (the first refusal is the answer),
/// then land's would_merge_with_settling of the squash and them into the config's integration branch with the
/// config's receipts (with_receipts), reported by would_merge_with_report with the settled paths (with_settled, onto
/// "integration, then each step's result": the first step's conflicted receipt paths settle to the integration tip;
/// each later step's to the result of the step before) or, when refused, land_error_report. It carries no savings.
fn with_answer(git: &Git, config: &Config, squash: &Squash, names: &[SquashName]) -> Result<Report, Report> {
    let with = names.iter().map(|name| resolve_squash(git, VERB, name)).collect::<Result<Vec<_>, _>>()?;
    let refs = guard_refs_for(config);
    let merged = with_receipts(config, |receipts| land::would_merge_with_settling(git, &refs, squash, &with, receipts));
    Ok(match merged {
        Ok(Settled { answer, settled }) => with_settled(
            would_merge_with_report(squash, &with, &answer),
            &settled,
            "integration, then each step's result",
        ),
        Err(error) => land_error_report(VERB, &error, &config.integration_branch),
    })
}
