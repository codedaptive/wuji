mod chained_exit;
mod chained_status;
mod decide_with_intent;
mod guard_facts;
mod guard_hook_from_args;
mod guard_hook_report;
mod hook_interpreter;
mod read_guard_refs;
mod run_chain;
mod run_chained_hook;
mod run_guard_hook;

#[cfg(all(test, unix))]
mod chained_status_tests;
#[cfg(test)]
mod decide_with_intent_tests;
#[cfg(test)]
mod guard_hook_from_args_tests;
#[cfg(test)]
mod guard_hook_report_tests;
#[cfg(test)]
mod hook_interpreter_tests;

pub(crate) use chained_exit::CHAINED_EXIT;
pub(crate) use chained_status::chained_status;
pub(crate) use decide_with_intent::decide_with_intent;
pub(crate) use guard_facts::GuardFacts;
pub(crate) use guard_hook_from_args::guard_hook_from_args;
pub(crate) use guard_hook_report::guard_hook_report;
pub(crate) use hook_interpreter::hook_interpreter;
pub(crate) use read_guard_refs::read_guard_refs;
pub(crate) use run_chain::run_chain;
pub(crate) use run_chained_hook::run_chained_hook;
pub(crate) use run_guard_hook::run_guard_hook;
