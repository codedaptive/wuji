//! run_guard_hook: `ccwuji guard-hook <name> [words...]`, the verb the guard's git hooks run by the binary's name
//! `ccwuji`. No unit test: every decision that reads the repository runs land, oplog and gitio for real.
//! guard_hook_from_args_tests and guard_hook_report_tests cover the words it reads for the guard's two hooks and the
//! reports it gives; decide_with_intent_tests covers when the facts are read and the verdicts on them.
//! Integration tests in crates/cli/tests/guard_runs/run_guard_hook_tests.rs: hook input on stdin that is not UTF-8
//! is refused (exit 3), with nothing moved; with the op log unreadable, a reference-transaction committed or aborted
//! is let through (exit 0, nothing printed) and a prepared one fails on the op log (exit 5).
//! guard_runs/guard_chain.rs: with a chain, an allowed reference-transaction and another hook run the chain's file
//! with their words and input and exit with its code, a refused move never runs it, another hook with no chain exits
//! 0 printing nothing, and with guard.json missing exits 2 "no-guard-config".
//! The integration tests in crates/cli/tests/guard_runs/guard.rs cover, with the built binary run by the hooks (the
//! fixture installs them with land::guard_install_chained, the code under `ccwuji guard install`) in a throwaway
//! repository, git run with GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1:
//! - an allowed move prints nothing on stdout or stderr, exit 0, also with --json;
//! - update-ref, commit and push against integration and origin are refused, with nothing moved;
//! - WUJI_OP naming no open intent is refused;
//! - apply_protected and publish's push pass;
//! - unguarded refs move freely;
//! - a push by the guarded remote's URL is refused like a push by its name, a push to another remote is allowed,
//!   and with the remote's URLs unreadable a push under another name is refused;
//! - with the hooks present and guard.json missing, a move fails closed with exit 2, outcome "no-guard-config";
//! - a guard.json that is not a guard config fails closed with exit 2, outcome "bad-config", naming the file.
//!
//! guard_runs/guard_evidence.rs: an update-ref moving or deleting a refs/wuji/evidence/ ref refused, evidence add
//! passing; an origin move under an open intent refused without the publish evidence or a rule, allowed with it; with
//! config.json undecodable, a move of origin to a commit refused (exit 2 "bad-config"), an unguarded ref moved.
//! guard_runs/guard_packs.rs: git pack-refs --all keeps origin, integration and an evidence ref at their values, also
//! with no publish evidence and with config.json undecodable, and a direct deletion of integration is still refused.

use std::io::Read;
use std::path::Path;

use gitio::Git;
use land::{read_guard_evidence, read_guard_packs, EvidenceRule, GuardHook, GuardVerdict, LandRefs};
use oplog::{open_intent, RefMove, WUJI_OP_ENV};

use super::{
    decide_with_intent, guard_hook_from_args, guard_hook_report, needs_rule, read_guard_refs, run_chain, GuardFacts,
};
use crate::args::{usage_report, UsageError};
use crate::config::{config_path, read_config};
use crate::report::{failure_report, Report};
use crate::shell::{config_refusal, ShellContext};

const VERB: &str = "guard-hook";
const INSTALLER: &str = "the harness that installs the guard";
/// The hooks the guard decides; every other hook name only runs the chain.
const GUARDED: [&str; 2] = ["reference-transaction", "pre-push"];

/// Reads guard.json under the common dir of the repository at `cwd` (read_guard_refs), for every hook name. A name
/// other than reference-transaction and pre-push runs the chain's file of that name at once (run_chain), with the
/// words after the name and the binary's stdin, which this verb does not read. For the guard's two: the hook's words
/// (after guard.json, because a pre-push needs guard.json's remote for its push URLs); then the hook's input from
/// stdin; then, only when the guard reads this hook's input (decide_with_intent), the facts (read_facts); then
/// land::guard_decide_with_packs's verdict. A refusal is reported; an allow runs the chain's file of the hook's name
/// with the words after the name and the same input (run_chain), and with nothing to run its report is exit Done and
/// empty (the binary prints none of it). A guard.json that is missing or is not a guard config is usage or
/// configuration (exit 2), and input that cannot be read is refused (exit 3): either way the guard cannot check the
/// move, so it fails closed. Words it cannot read are usage (exit 2). config.json is read only for a line creating or
/// moving the origin branch to a commit that is not git pack-refs copying origin (an origin deletion, a symbolic line
/// or a pack's line is decided without the rule); unreadable or undecodable, it is config_refusal (exit 2
/// "bad-config", naming the file). Git failing, or the op log failing when read, is failure_report (exit 5). No lock;
/// moves nothing.
pub fn run_guard_hook(context: &ShellContext, cwd: &Path) -> Report {
    decide(context, cwd).unwrap_or_else(|report| report)
}

fn decide(context: &ShellContext, cwd: &Path) -> Result<Report, Report> {
    let git = Git::new(cwd);
    let common = git.common_dir().map_err(|error| failure_report(VERB, &error.to_string()))?;
    let refs = read_guard_refs(&git, &common)?;
    let rest = &context.args.rest;
    if let Some((name, words)) = rest.split_first().filter(|(name, _)| !GUARDED.contains(&name.as_str())) {
        return Ok(run_chain(&git, &common, name, None, words, None));
    }
    let hook = hook(context, &git, &refs)?;
    let input = read_input()?;
    let verdict = decide_with_intent(&hook, &input, &refs, || read_facts(&git, &common, &hook, &input, &refs))?;
    Ok(match verdict {
        GuardVerdict::Allow => run_chain(&git, &common, &rest[0], Some(&verdict), &rest[1..], Some(input.as_bytes())),
        GuardVerdict::Refuse { .. } => guard_hook_report(&verdict),
    })
}

/// In order: the open intent's moves, land::read_guard_evidence's facts, land::read_guard_packs's facts (either's
/// error: failure_report), then the config's rule and hotfix list, read only when needs_rule says some origin line
/// creates or moves the origin branch to a commit and is not a pack-refs copy of origin, which needs no publish
/// evidence.
fn read_facts(git: &Git, common: &Path, hook: &GuardHook, input: &str, refs: &LandRefs) -> Result<GuardFacts, Report> {
    let moves = open_moves(common)?;
    let evidence =
        read_guard_evidence(git, hook, input, refs).map_err(|error| failure_report(VERB, &error.to_string()))?;
    let packs = read_guard_packs(git, hook, input, refs).map_err(|error| failure_report(VERB, &error.to_string()))?;
    let origin = format!("refs/heads/{}", refs.origin_branch);
    let (rule, hotfix) = if needs_rule(&evidence, &packs, &origin) { read_rule(common)? } else { (None, None) };
    Ok(GuardFacts { moves, rule, hotfix, evidence, packs })
}

/// The config's rule and hotfix list. No config is no rule, which the guard refuses for a forward move of the origin
/// branch, so it fails closed; a config that cannot be read or decoded is config_refusal, naming the file.
fn read_rule(common: &Path) -> Result<(Option<EvidenceRule>, Option<land::HotfixRule>), Report> {
    match read_config(common) {
        Ok(config) => Ok(config.map_or((None, None), |config| (config.evidence, config.hotfix))),
        Err(error) => Err(config_refusal(VERB, &error, &config_path(common))),
    }
}

/// The words of one of the guard's two hooks; words it cannot read are usage (exit 2), with the verb's usage line
/// as next.
fn hook(context: &ShellContext, git: &Git, refs: &LandRefs) -> Result<GuardHook, Report> {
    guard_hook_from_args(&context.args.rest, || git.remote_push_urls(&refs.remote).ok()).map_err(|reason| Report {
        next: context.args.verb.usage.to_string(),
        ..usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json })
    })
}

/// The moves of the open intent WUJI_OP names; None when it is unset or not unicode.
fn open_moves(common: &Path) -> Result<Option<Vec<RefMove>>, Report> {
    match std::env::var(WUJI_OP_ENV) {
        Ok(op) => open_intent(common, &op).map_err(|error| failure_report(VERB, &error.to_string())),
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
