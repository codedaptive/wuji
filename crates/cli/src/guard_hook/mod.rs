//! `ccwuji guard-hook <name>`: the hook's words read as a land::GuardHook, the guard's verdict as a report, what the
//! hook reads from the repository for the verdict (guard.json's branches, the open intent's moves, the evidence rule,
//! the origin lines' evidence and the pack facts), the guard's verdict with those facts read only when the verdict
//! can depend on them, the repository's own hook run after it from guard.json's chain with its exit code passed on,
//! and the runner the guard's git hooks call.

mod bare_chain_top;
mod chained_exit;
mod chained_status;
mod decide_with_intent;
mod guard_facts;
mod guard_hook_from_args;
mod guard_hook_report;
mod needs_rule;
mod read_guard_refs;
mod run_chain;
mod run_chained_hook;
mod run_guard_hook;

#[cfg(test)]
mod bare_chain_top_tests;
#[cfg(all(test, unix))]
mod chained_status_tests;
#[cfg(test)]
mod decide_with_intent_tests;
#[cfg(test)]
mod guard_hook_from_args_tests;
#[cfg(test)]
mod guard_hook_report_tests;
#[cfg(test)]
mod needs_rule_tests;

pub(crate) use bare_chain_top::bare_chain_top;
pub(crate) use chained_exit::CHAINED_EXIT;
pub(crate) use chained_status::chained_status;
pub(crate) use decide_with_intent::decide_with_intent;
pub(crate) use guard_facts::GuardFacts;
pub(crate) use guard_hook_from_args::guard_hook_from_args;
pub(crate) use guard_hook_report::guard_hook_report;
pub(crate) use needs_rule::needs_rule;
pub(crate) use read_guard_refs::read_guard_refs;
pub(crate) use run_chain::run_chain;
pub(crate) use run_chained_hook::run_chained_hook;
pub(crate) use run_guard_hook::run_guard_hook;
