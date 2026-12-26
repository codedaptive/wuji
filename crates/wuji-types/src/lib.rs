//! Past the 150-line limit because this is the crate's bridge for its root files; each folder's mod.rs bridges its own.

mod change_id;
mod folders;
mod join;
mod json;
mod land;
mod landing;
mod locks;
mod merge;
mod op;
mod snapshot;
mod system;
mod trailers;

pub use change_id::*;
pub use folders::*;
pub use join::*;
pub use json::*;
pub use land::*;
pub use landing::*;
pub use locks::*;
pub use merge::*;
pub use op::*;
pub use snapshot::*;
pub use system::*;
pub use trailers::*;

mod baseline_query;
mod commit_info;
mod config_scope;
mod config_scope_word;
mod config_setting;
mod decide_lock_staleness;
mod drop_nested_paths;
mod dropped_as_emptied;
mod entry_kind;
mod exclude;
mod fetch_ref_outcome;
mod folder_move_outcome;
mod git_error;
mod git_error_display;
mod git_error_from_tree_entry_error;
mod git_error_from_tree_with_paths_answer_error;
mod git_error_is_identity_unknown;
mod git_error_is_killed_by_signal;
mod git_error_is_no_folder;
mod git_error_is_pre_push_refusal;
mod git_error_is_unavailable;
mod git_error_is_unreachable;
mod git_error_no_folder;
mod git_error_refusal;
mod git_error_signing_failed;
mod git_error_unavailable_reason;
mod git_path;
mod git_reads_absolute;
mod hooked_commit_outcome;
mod hooked_commit_refusal;
mod index_tree_error;
mod index_tree_error_display;
mod line_diff;
mod line_hunk;
mod local_host_name;
mod lock_error;
mod lock_error_display;
mod lock_error_removed_guards;
mod lock_error_source;
mod lock_error_with_removed_guards;
mod lock_record;
mod lock_staleness;
mod merge_tree_outcome;
mod nested_pin;
mod not_a_repository_stderr;
mod oid;
mod oid_as_str;
mod oid_display;
mod oid_is_zero;
mod oid_parse;
mod oid_short_id;
mod operation_label;
mod oplog_error;
mod oplog_error_display;
mod oplog_error_source;
mod patch_id;
mod patch_id_as_str;
mod patch_id_parse;
mod path_kind;
mod path_text;
mod person;
mod pid_state;
mod push_lease;
mod push_outcome;
mod push_ref;
mod push_refusal;
mod realpath_forgiving;
mod recover_fold;
mod recover_stopped;
mod recover_stopped_display;
mod recover_stopped_source;
mod ref_move;
mod ref_update;
mod rename_error;
mod rename_error_display;
mod rename_error_source;
mod replay_outcome;
mod signing_failed;
mod signing_failed_stderr;
mod split_lines;
mod star_arm;
mod status_paths;
mod strip_verbatim;
mod tree_entry_error;
mod tree_entry_error_display;
mod tree_entry_kind;
mod tree_with_paths_answer_error;
mod tree_with_paths_answer_error_display;
mod tree_with_paths_refusal;
mod tree_with_paths_refusal_display;
mod unavailable_reason_prefix;
mod unavailable_stderr;
mod update_refs_outcome;
mod version;
mod version_floor;
mod version_floor_refusal;
mod version_parse;
mod wild;
mod wildmatch;
mod worktree;

pub use baseline_query::BaselineQuery;
pub use commit_info::CommitInfo;
pub use config_scope::ConfigScope;
pub use config_setting::ConfigSetting;
pub use decide_lock_staleness::decide_lock_staleness;
pub use drop_nested_paths::drop_nested_paths;
pub use dropped_as_emptied::dropped_as_emptied;
pub use entry_kind::EntryKind;
pub use exclude::Exclude;
pub use fetch_ref_outcome::FetchRefOutcome;
pub use folder_move_outcome::FolderMoveOutcome;
pub use git_error::GitError;
pub use git_path::git_path;
pub use git_reads_absolute::git_reads_absolute;
pub use hooked_commit_outcome::HookedCommitOutcome;
pub use hooked_commit_refusal::HookedCommitRefusal;
pub use index_tree_error::IndexTreeError;
pub use line_diff::line_diff;
pub use line_hunk::LineHunk;
pub use lock_error::LockError;
pub use lock_record::LockRecord;
pub use lock_staleness::LockStaleness;
pub use merge_tree_outcome::MergeTreeOutcome;
pub use nested_pin::NestedPin;
pub use not_a_repository_stderr::NOT_A_REPOSITORY_STDERR;
pub use oid::Oid;
pub use operation_label::OperationLabel;
pub use oplog_error::OplogError;
pub use patch_id::PatchId;
pub use path_kind::PathKind;
pub use path_text::path_text;
pub use person::Person;
pub use pid_state::PidState;
pub use push_lease::PushLease;
pub use push_outcome::PushOutcome;
pub use push_ref::PushRef;
pub use push_refusal::PushRefusal;
pub use realpath_forgiving::realpath_forgiving;
pub use recover_fold::recover_fold;
pub use recover_stopped::RecoverStopped;
pub use ref_move::RefMove;
pub use ref_update::RefUpdate;
pub use rename_error::RenameError;
pub use replay_outcome::ReplayOutcome;
pub use signing_failed::SigningFailed;
pub use signing_failed_stderr::SIGNING_FAILED_STDERR;
pub use split_lines::split_lines;
pub use status_paths::StatusPaths;
pub use tree_entry_error::TreeEntryError;
pub use tree_entry_kind::TreeEntryKind;
pub use tree_with_paths_answer_error::TreeWithPathsAnswerError;
pub use tree_with_paths_refusal::TreeWithPathsRefusal;
pub use unavailable_reason_prefix::UNAVAILABLE_REASON_PREFIX;
pub use unavailable_stderr::UNAVAILABLE_STDERR;
pub use update_refs_outcome::UpdateRefsOutcome;
pub use version::Version;
pub use wildmatch::wildmatch;
pub use worktree::Worktree;

#[cfg(test)]
mod config_scope_word_tests;
#[cfg(test)]
mod decide_lock_staleness_tests;
#[cfg(test)]
mod drop_nested_paths_tests;
#[cfg(test)]
mod dropped_as_emptied_tests;
#[cfg(test)]
mod entry_kind_tests;
#[cfg(test)]
mod git_error_display_tests;
#[cfg(test)]
mod git_error_from_tree_entry_error_tests;
#[cfg(test)]
mod git_error_from_tree_with_paths_answer_error_tests;
#[cfg(test)]
mod git_error_is_identity_unknown_tests;
#[cfg(test)]
mod git_error_is_killed_by_signal_tests;
#[cfg(test)]
mod git_error_is_no_folder_tests;
#[cfg(test)]
mod git_error_is_pre_push_refusal_tests;
#[cfg(test)]
mod git_error_is_unavailable_tests;
#[cfg(test)]
mod git_error_is_unreachable_tests;
#[cfg(test)]
mod git_error_no_folder_tests;
#[cfg(test)]
mod git_error_refusal_tests;
#[cfg(test)]
mod git_error_signing_failed_tests;
#[cfg(test)]
mod git_error_tests;
#[cfg(test)]
mod git_error_unavailable_reason_tests;
#[cfg(test)]
mod git_path_tests;
#[cfg(test)]
mod git_reads_absolute_tests;
#[cfg(test)]
mod index_tree_error_display_tests;
#[cfg(test)]
mod index_tree_error_tests;
#[cfg(test)]
mod line_diff_tests;
#[cfg(test)]
mod local_host_name_tests;
#[cfg(test)]
mod lock_error_display_tests;
#[cfg(test)]
mod lock_error_removed_guards_tests;
#[cfg(test)]
mod lock_error_source_tests;
#[cfg(test)]
mod lock_error_with_removed_guards_tests;
#[cfg(test)]
mod oid_as_str_tests;
#[cfg(test)]
mod oid_display_tests;
#[cfg(test)]
mod oid_is_zero_tests;
#[cfg(test)]
mod oid_parse_tests;
#[cfg(test)]
mod oid_short_id_tests;
#[cfg(test)]
mod oid_tests;
#[cfg(test)]
mod oplog_error_display_tests;
#[cfg(test)]
mod oplog_error_source_tests;
#[cfg(test)]
mod patch_id_as_str_tests;
#[cfg(test)]
mod patch_id_parse_tests;
#[cfg(test)]
mod patch_id_tests;
#[cfg(test)]
mod path_kind_tests;
#[cfg(test)]
mod path_text_tests;
#[cfg(test)]
mod realpath_forgiving_tests;
#[cfg(test)]
mod recover_fold_tests;
#[cfg(test)]
mod recover_stopped_display_tests;
#[cfg(test)]
mod recover_stopped_source_tests;
#[cfg(test)]
mod rename_error_display_tests;
#[cfg(test)]
mod rename_error_source_tests;
#[cfg(test)]
mod split_lines_tests;
#[cfg(test)]
mod star_arm_tests;
#[cfg(test)]
mod strip_verbatim_tests;
#[cfg(test)]
mod tree_entry_error_display_tests;
#[cfg(test)]
mod tree_entry_error_tests;
#[cfg(test)]
mod tree_with_paths_answer_error_display_tests;
#[cfg(test)]
mod tree_with_paths_refusal_display_tests;
#[cfg(test)]
mod tree_with_paths_refusal_tests;
#[cfg(test)]
mod version_floor_refusal_tests;
#[cfg(test)]
mod version_floor_tests;
#[cfg(test)]
mod version_parse_tests;
#[cfg(test)]
mod version_tests;
#[cfg(test)]
mod wildmatch_tests;
