//! Making a folder: a zone's standing folder or a request's, under the folders lock, locked in git, recorded with
//! its volume and filled; reading and rewriting what a request folder stands on, and the merge a zone folder
//! stands on.

mod attach_head;
mod attempt_refs_left_text;
mod attempts_remain_text;
mod branch_holder;
mod branch_step;
mod branch_step_after;
mod check_before_make;
mod existing_folder;
mod failed_op_refusal;
mod fill_folder;
mod folder_error;
mod folder_error_display;
mod folder_error_source;
mod folder_setup;
mod folder_text;
mod folders_wait_default;
mod git_cone;
mod make_branch;
mod make_or_refill;
mod make_request_folder;
mod make_request_folder_on;
mod make_request_folder_on_waiting;
mod make_request_folder_waiting;
mod make_zone_folder;
mod make_zone_folder_waiting;
mod narrow_whole_refusal;
mod not_removed_unsaved_text;
mod orphan_error_text;
mod other_base_refusal;
mod read_folder_record;
mod read_record_and_partners;
mod read_recorded_base;
mod read_zone_merge;
mod refill_cone;
mod refill_folder;
mod remove_locked_worktree;
mod repeat;
mod repeat_decision;
mod rewrite_request_base;
mod set_zone_merge;
mod set_zone_paths;
mod set_zone_paths_waiting;
mod skip_refill;
mod turn_whole_refusal;
mod with_folders_lock;
mod write_folder_lock;
mod write_folder_record;
mod zone_merge_check;
mod zone_paths_record;
mod zone_start;
mod zone_start_for;

#[cfg(test)]
mod other_base_refusal_tests;
#[cfg(test)]
mod attempt_refs_left_text_tests;
#[cfg(test)]
mod attempts_remain_text_tests;
#[cfg(test)]
mod branch_holder_tests;
#[cfg(test)]
mod branch_step_after_tests;
#[cfg(test)]
mod folder_error_display_tests;
#[cfg(test)]
mod folder_error_source_tests;
#[cfg(test)]
mod folder_text_tests;
#[cfg(test)]
mod folders_wait_default_tests;
#[cfg(test)]
mod orphan_error_text_tests;
#[cfg(test)]
mod narrow_whole_refusal_tests;
#[cfg(test)]
mod not_removed_unsaved_text_tests;
#[cfg(test)]
mod failed_op_refusal_tests;
#[cfg(test)]
mod refill_cone_tests;
#[cfg(test)]
mod repeat_decision_tests;
#[cfg(test)]
mod skip_refill_tests;
#[cfg(test)]
mod turn_whole_refusal_tests;
#[cfg(test)]
mod zone_merge_check_tests;
#[cfg(test)]
mod zone_paths_record_tests;
#[cfg(test)]
mod zone_start_for_tests;

pub(crate) use branch_holder::branch_holder;
pub(crate) use branch_step::BranchStep;
pub(crate) use existing_folder::existing_folder;
pub use folder_error::FolderError;
pub use folder_setup::FolderSetup;
pub(crate) use folders_wait_default::FOLDERS_WAIT_DEFAULT;
pub(crate) use git_cone::git_cone;
pub(crate) use make_branch::make_branch;
pub(crate) use make_or_refill::make_or_refill;
pub use make_request_folder::make_request_folder;
pub use make_request_folder_on::make_request_folder_on;
pub use make_request_folder_on_waiting::make_request_folder_on_waiting;
pub use make_request_folder_waiting::make_request_folder_waiting;
pub use make_zone_folder::make_zone_folder;
pub use make_zone_folder_waiting::make_zone_folder_waiting;
pub(crate) use narrow_whole_refusal::narrow_whole_refusal;
pub use read_folder_record::read_folder_record;
pub(crate) use read_record_and_partners::read_record_and_partners;
pub use read_recorded_base::read_recorded_base;
pub use read_zone_merge::read_zone_merge;
pub(crate) use failed_op_refusal::failed_op_refusal;
pub(crate) use refill_cone::refill_cone;
pub(crate) use remove_locked_worktree::remove_locked_worktree;
pub(crate) use repeat::Repeat;
pub(crate) use repeat_decision::repeat_decision;
pub use rewrite_request_base::rewrite_request_base;
pub use set_zone_merge::set_zone_merge;
pub use set_zone_paths::set_zone_paths;
pub use set_zone_paths_waiting::set_zone_paths_waiting;
pub(crate) use turn_whole_refusal::turn_whole_refusal;
pub(crate) use with_folders_lock::with_folders_lock;
pub(crate) use write_folder_record::write_folder_record;
pub(crate) use zone_merge_check::zone_merge_check;
pub(crate) use zone_paths_record::zone_paths_record;
pub(crate) use zone_start::ZoneStart;
