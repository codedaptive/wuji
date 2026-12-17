//! guard: installs and reads Wuji's git hooks, with an optional chain folder whose hooks they run, and decides that
//! only Wuji moves integration and origin and the evidence refs, and that origin moves forward only with its
//! publish evidence (or, for a hotfix, its hotfix evidence).
//! It is allowed past 150 lines because it is the module's bridge: one declaration per file of the module.

mod chain_error;
mod chain_error_display;
mod chain_error_source;
mod chain_file_runnable;
mod chain_hook_names;
mod chain_hooks;
mod check_chain;
mod check_hooks_path;
mod classify_hook;
mod create_with_redraw;
mod decide_chained_hook;
mod decide_config_write;
mod decide_hook_writes;
mod decide_hooks_path;
mod decide_hooks_path_for;
mod decide_hooks_path_setting;
mod decide_uninstall;
mod decide_with_evidence;
mod draw_temp_path;
mod git_hook_names;
mod guard_chain_state;
mod guard_chain_status;
mod guard_config_path;
mod guard_config_text;
mod guard_decide;
mod guard_decide_with_evidence;
mod guard_decide_with_hotfix;
mod guard_decide_with_packs;
mod guard_error;
mod guard_error_display;
mod guard_error_source;
mod guard_file;
mod guard_hook;
mod guard_hook_names;
mod guard_hook_script;
mod guard_install_chained;
mod guard_owner;
mod guard_removed;
mod guard_state;
mod guard_status;
mod guard_uninstall;
mod guard_verdict;
mod guarded_push;
mod hook_line;
mod hook_lines;
mod hook_mode;
mod hook_state;
mod hook_value;
mod hooks_path_error;
mod hooks_path_error_display;
mod hooks_path_error_source;
mod hooks_path_verdict;
mod intended;
mod is_zero;
mod list_chain_hooks;
mod old_guard_hook_script;
mod origin_evidence;
mod pack_line;
mod packed_ref;
mod parse_guard_config;
mod read_guard_chain;
mod read_guard_config;
mod read_guard_evidence;
mod read_guard_file;
mod read_guard_packs;
mod read_hook;
mod read_hooks;
mod read_line;
mod read_optional;
mod read_value;
mod ref_facts;
mod resolve_chain;
mod rewrite_old_guard_hooks;
mod rewrite_old_hooks_in;
mod set_exec_bits;
mod shared_hooks_path;
mod shared_removal;
mod write_replacing;

#[cfg(test)]
mod chain_error_display_tests;
#[cfg(test)]
mod chain_error_source_tests;
#[cfg(test)]
mod chain_hook_names_tests;
#[cfg(test)]
mod classify_hook_tests;
#[cfg(test)]
mod create_with_redraw_tests;
#[cfg(test)]
mod decide_chained_hook_tests;
#[cfg(test)]
mod decide_config_write_tests;
#[cfg(test)]
mod decide_hook_writes_tests;
#[cfg(test)]
mod decide_hooks_path_for_tests;
#[cfg(test)]
mod decide_hooks_path_setting_tests;
#[cfg(test)]
mod decide_hooks_path_tests;
#[cfg(test)]
mod decide_uninstall_tests;
#[cfg(test)]
mod draw_temp_path_tests;
#[cfg(test)]
mod guard_config_path_tests;
#[cfg(test)]
mod guard_decide_tests;
#[cfg(test)]
mod guard_decide_with_evidence_tests;
#[cfg(test)]
mod guard_decide_with_hotfix_tests;
#[cfg(test)]
mod guard_decide_with_packs_tests;
#[cfg(test)]
mod guard_error_display_tests;
#[cfg(test)]
mod guard_error_source_tests;
#[cfg(test)]
mod guard_hook_script_tests;
#[cfg(test)]
mod hooks_path_error_display_tests;
#[cfg(test)]
mod hooks_path_error_source_tests;
#[cfg(test)]
mod old_guard_hook_script_tests;
#[cfg(test)]
mod packed_ref_tests;
#[cfg(test)]
mod parse_guard_config_tests;
#[cfg(test)]
mod resolve_chain_tests;

pub use chain_error::ChainError;
pub use chain_file_runnable::chain_file_runnable;
pub use check_chain::check_chain;
pub use check_hooks_path::check_hooks_path;
pub use decide_chained_hook::decide_chained_hook;
pub use guard_chain_state::GuardChainState;
pub use guard_chain_status::guard_chain_status;
pub use guard_decide_with_evidence::guard_decide_with_evidence;
pub use guard_decide_with_hotfix::guard_decide_with_hotfix;
pub use guard_decide_with_packs::guard_decide_with_packs;
pub use guard_error::GuardError;
pub use guard_file::GuardFile;
pub use guard_hook::GuardHook;
pub use guard_install_chained::guard_install_chained;
pub use guard_removed::GuardRemoved;
pub use guard_state::GuardState;
pub use guard_status::guard_status;
pub use guard_uninstall::guard_uninstall;
pub use guard_verdict::GuardVerdict;
pub use hook_state::HookState;
pub use hooks_path_error::HooksPathError;
pub use origin_evidence::OriginEvidence;
pub use read_guard_chain::read_guard_chain;
pub use read_guard_config::read_guard_config;
pub use read_guard_evidence::read_guard_evidence;
pub use read_guard_file::read_guard_file;
pub use read_guard_packs::read_guard_packs;
pub use ref_facts::RefFacts;
pub use rewrite_old_guard_hooks::rewrite_old_guard_hooks;
pub use shared_hooks_path::SharedHooksPath;
pub use shared_removal::SharedRemoval;

pub(crate) use guard_decide::guard_decide;
pub(crate) use is_zero::is_zero;
pub(crate) use write_replacing::write_replacing;
