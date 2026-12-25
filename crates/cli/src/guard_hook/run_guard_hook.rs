use std::io::Read;
use std::path::Path;

use gitio::Git;
use land::read_guard_packs;
use verbs::args::{usage_report, UsageError};
use verbs::report::{failure_report, Report};
use wuji_api::{GitRemote, GitRepo, LogOps};
use wuji_system::System;
use wuji_types::{GuardFile, GuardHook, GuardVerdict, LandRefs, RefMove, WUJI_OP_ENV};

use super::{decide_with_intent, guard_hook_from_args, guard_hook_report, read_guard_refs, run_chain, GuardFacts};
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "guard-hook";
const INSTALLER: &str = "the harness that installs the guard";
/// The hooks the guard decides; every other hook name only runs the chain.
const GUARDED: [&str; 2] = ["reference-transaction", "pre-push"];

pub fn run_guard_hook(context: &ShellContext, cwd: &Path) -> Report {
    decide(context, cwd).unwrap_or_else(|report| report)
}

fn decide(context: &ShellContext, cwd: &Path) -> Result<Report, Report> {
    let git = Git::new(cwd);
    let common = git.common_dir().map_err(|error| failure_report(VERB, &error.to_string()))?;
    let file = read_guard_refs(&git, &common)?;
    let rest = &context.args.rest;
    if let Some((name, words)) = rest.split_first().filter(|(name, _)| !GUARDED.contains(&name.as_str())) {
        return Ok(run_chain(&git, cwd, &common, name, None, words, None));
    }
    let hook = hook(context, &git, &file.refs)?;
    let input = read_input()?;
    let verdict = decide_with_intent(&hook, &input, &file.refs, &file.protected, || {
        read_facts(&git, &common, &hook, &input, &file)
    })?;
    Ok(match verdict {
        GuardVerdict::Allow => {
            run_chain(&git, cwd, &common, &rest[0], Some(&verdict), &rest[1..], Some(input.as_bytes()))
        }
        GuardVerdict::Refuse { .. } => guard_hook_report(&verdict),
    })
}

fn read_facts(
    git: &Git,
    common: &Path,
    hook: &GuardHook,
    input: &str,
    file: &GuardFile,
) -> Result<GuardFacts, Report> {
    let moves = open_moves(git, common)?;
    let packs = read_guard_packs(git, &System, hook, input, &file.refs, &file.protected)
        .map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(GuardFacts { moves, packs })
}

/// The words of one of the guard's two hooks; words it cannot read are usage (exit 2), with the verb's usage line
/// as next.
fn hook(context: &ShellContext, git: &Git, refs: &LandRefs) -> Result<GuardHook, Report> {
    guard_hook_from_args(&context.args.rest, || git.remote_push_urls(&refs.remote).ok()).map_err(|reason| Report {
        next: context.args.verb.usage.to_string(),
        ..usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json })
    })
}

fn open_moves(git: &Git, common: &Path) -> Result<Option<Vec<RefMove>>, Report> {
    match std::env::var(WUJI_OP_ENV) {
        Ok(op) => with_op_log(git, common, |log| log.open_intent(&op))
            .map_err(|error| failure_report(VERB, &error.to_string())),
        Err(_) => Ok(None),
    }
}

/// All of stdin as UTF-8 text; a read error or bytes that are not UTF-8 are refused, with next: repeat the git
/// command, then `ccwuji guard install --actor <name>` if it fails again.
fn read_input() -> Result<String, Report> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())
        .and_then(|_| String::from_utf8(bytes).map_err(|error| format!("it is not UTF-8: {error}")))
        .map_err(|why| {
            refuse(
                format!("the guard cannot read the hook's input ({why}), so it fails closed"),
                "repeat the git command; if the guard still cannot read its input, run ccwuji guard install \
                 --actor <name>",
            )
        })
}

/// A refusal the cli gives before guard_decide_with_packs runs, rendered as guard_hook_report renders the
/// guard's own.
fn refuse(why: String, next: &str) -> Report {
    guard_hook_report(&GuardVerdict::Refuse { why, owner: INSTALLER.to_string(), next: next.to_string() })
}
