//! ccwuji save and ccwuji snapshot: save's runner, the sentence and --path names it takes, the run it reads before its
//! lock, the save rule it and join check changed paths against (with its default refuse list), the snapshot target a
//! folder saves to (shared by both verbs), the report of a save and the lines and field of what it saved (shared with
//! join), of a save that did not happen, of one the save rule refused (shared with join) and of one that failed in a
//! step that may follow its snapshot ref's move; the line of a file the size cap left unsaved (shared with status and
//! absorb); snapshot's runner, the report of a snapshot, of a snapshot that did not happen and of one run in a zone
//! folder.

mod cap_refused_line;
mod checkout_lock;
mod checkout_paths_refused_report;
mod checkout_run_for;
mod checkout_save_report;
mod checkout_target;
mod commit_save;
mod default_save_refuse;
mod find_checkout_move;
mod finish_checkout_move;
mod left_behind_report;
mod paths_refused_report;
mod request_of_target;
mod run_checkout_save;
mod run_save;
mod run_snapshot;
mod save_error_report;
mod save_local;
mod save_report;
mod save_rule_for;
mod save_run_for;
mod save_sentence;
mod save_step_failure;
mod saved_local;
mod saved_part;
mod saved_report;
mod snapshot_error_report;
mod snapshot_report;
mod snapshot_target_for;
mod whole_tree_save_rule;
mod zone_folder_refusal;

#[cfg(test)]
mod cap_refused_line_tests;
#[cfg(test)]
mod checkout_lock_tests;
#[cfg(test)]
mod checkout_paths_refused_report_tests;
#[cfg(test)]
mod checkout_save_report_tests;
#[cfg(test)]
mod checkout_target_tests;
#[cfg(test)]
mod default_save_refuse_tests;
#[cfg(test)]
mod find_checkout_move_tests;
#[cfg(test)]
mod left_behind_report_tests;
#[cfg(test)]
mod paths_refused_report_tests;
#[cfg(test)]
mod request_of_target_tests;
#[cfg(test)]
mod save_error_report_tests;
#[cfg(test)]
mod save_report_tests;
#[cfg(test)]
mod save_rule_for_tests;
#[cfg(test)]
mod save_run_for_tests;
#[cfg(test)]
mod save_sentence_tests;
#[cfg(test)]
mod save_step_failure_tests;
#[cfg(test)]
mod saved_part_tests;
#[cfg(test)]
mod snapshot_error_report_tests;
#[cfg(test)]
mod snapshot_report_tests;
#[cfg(test)]
mod snapshot_target_for_tests;
#[cfg(test)]
mod whole_tree_save_rule_tests;
#[cfg(test)]
mod zone_folder_refusal_tests;

pub(crate) use cap_refused_line::cap_refused_line;
pub(crate) use checkout_lock::checkout_lock;
pub(crate) use checkout_paths_refused_report::checkout_paths_refused_report;
pub(crate) use checkout_run_for::checkout_run_for;
pub(crate) use checkout_save_report::checkout_save_report;
pub(crate) use checkout_target::checkout_target;
pub(crate) use commit_save::commit_save;
pub(crate) use default_save_refuse::DEFAULT_SAVE_REFUSE;
pub(crate) use find_checkout_move::find_checkout_move;
pub(crate) use finish_checkout_move::finish_checkout_move;
pub(crate) use left_behind_report::left_behind_report;
pub(crate) use paths_refused_report::paths_refused_report;
pub(crate) use request_of_target::request_of_target;
pub(crate) use run_checkout_save::run_checkout_save;
pub(crate) use run_save::run_save;
pub(crate) use run_snapshot::run_snapshot;
pub(crate) use save_error_report::save_error_report;
pub(crate) use save_local::save_local;
pub(crate) use save_report::save_report;
pub(crate) use save_rule_for::save_rule_for;
pub(crate) use save_run_for::save_run_for;
pub(crate) use save_sentence::save_sentence;
pub(crate) use save_step_failure::save_step_failure;
pub(crate) use saved_local::SavedLocal;
pub(crate) use saved_part::saved_part;
pub(crate) use saved_report::saved_report;
pub(crate) use snapshot_error_report::snapshot_error_report;
pub(crate) use snapshot_report::snapshot_report;
pub(crate) use snapshot_target_for::snapshot_target_for;
pub(crate) use whole_tree_save_rule::whole_tree_save_rule;
pub(crate) use zone_folder_refusal::zone_folder_refusal;
