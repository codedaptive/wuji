//! Past the 150-line limit because it is the crate's only bridge: one line per file of a flat crate, and nothing else.

mod admin_dir_of;
mod blob_entry_kind;
mod commit_info_from_details;
mod config_setting_from_vcs;
mod delete_receipts;
mod excludes_for_vcs;
mod fetch_ref_outcome_from_fetch;
mod folder_move_outcome_from_vcs;
mod folder_move_past_identical_untracked;
mod git;
mod git_changed_files;
mod git_check_ref_format;
mod git_commit_info;
mod git_commit_tree;
mod git_commit_with_hooks;
mod git_common_dir;
mod git_config_setting;
mod git_disk_usage_only;
mod git_error_from_vcs_error;
mod git_error_in_folder;
mod git_fetch_ref;
mod git_first_parent_list;
mod git_folder_move_with_receipts;
mod git_git_dir;
mod git_head;
mod git_hooks_path;
mod git_hooks_path_setting;
mod git_impl_git_folder;
mod git_impl_git_history;
mod git_impl_git_objects;
mod git_impl_git_refs;
mod git_impl_git_remote;
mod git_impl_git_repo;
mod git_impl_merge_store;
mod git_index_tree;
mod git_is_ancestor;
mod git_is_sparse;
mod git_list_refs;
mod git_ls_remote;
mod git_maintenance;
mod git_merge_base;
mod git_merge_tree;
mod git_nested_pins;
mod git_new;
mod git_object_bytes;
mod git_output_chars;
mod git_patch_id;
mod git_path_kind;
mod git_push_labelled;
mod git_put_on_branch;
mod git_range_diff_ranges;
mod git_read_ref;
mod git_remote_push_urls;
mod git_replay;
mod git_replay_available;
mod git_rev_list;
mod git_rev_parse;
mod git_set_index;
mod git_snapshot_tree_excluding;
mod git_sparse_add;
mod git_sparse_list;
mod git_sparse_off;
mod git_sparse_set;
mod git_status_paths;
mod git_system_version;
mod git_toplevel;
mod git_trailers;
mod git_tree_entry;
mod git_tree_entry_kind;
mod git_tree_entry_typed;
mod git_tree_of;
mod git_tree_of_files;
mod git_tree_with_blobs;
mod git_tree_with_paths_answered;
mod git_update_refs;
mod git_update_refs_labelled;
mod git_version;
mod git_with_merge_rules;
mod git_with_trailers;
mod git_worktree_add;
mod git_worktree_fill;
mod git_worktree_list;
mod git_worktree_remove;
mod git_write_blob;
mod git_write_blob_paths;
mod hooked_commit_outcome_from_vcs;
mod identical_untracked_candidates;
mod in_folder;
mod index_tree_from_outcome;
mod into_git_error;
mod label_for_vcs;
mod listing_from_query;
mod merge_rules;
mod merge_rules_apply;
mod merge_rules_diagnostics;
mod merge_rules_note;
mod merge_store;
mod merge_tree_outcome_from_merge;
mod nested_pins_from_vcs;
mod no_nul;
mod oid_from_revision;
mod path_from_repo;
mod path_kind_from_entry_kind;
mod paths_from_changes;
mod peeled_tree;
mod push_outcome_from_vcs;
mod realpath_forgiving;
mod receipt_candidates;
mod ref_list_from_values;
mod ref_moves_from_updates;
mod ref_pushes_from_push_refs;
mod replay_available_from_vcs;
mod replay_outcome_from_vcs;
mod same_tree_entry;
mod signed_commit_from_vcs;
mod signing_failure_error;
mod status_paths_from_changes;
mod system_version;
mod tree_entry_blob;
mod tree_entry_kind_from_revision_entry_kind;
mod tree_with_paths_answer_from_vcs;
mod union_tables;
mod update_refs_outcome_from_move;
mod usable_worktree_path;
mod vcs_person;
mod windows_form;
mod with_backslashes;
mod worktrees_from_siblings;

pub use git::Git;
pub use merge_rules::MergeRules;
pub use realpath_forgiving::realpath_forgiving;
pub use wuji_types::{
    BaselineQuery, CommitInfo, ConfigScope, ConfigSetting, EntryKind, Exclude, FetchRefOutcome, FolderMoveOutcome, GitError,
    HookedCommitOutcome, HookedCommitRefusal, HooksPathSetting, IndexTreeError, MergeTreeOutcome, NestedPin,
    Oid, OperationLabel, PatchId, PathKind, Person, PushLease, PushOutcome, PushRef, PushRefusal, RefUpdate,
    ReplayOutcome, SigningFailed, StatusPaths, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError,
    TreeWithPathsRefusal, UpdateRefsOutcome, Version, Worktree, git_path, path_text,
};

#[cfg(test)]
mod admin_dir_of_tests;
#[cfg(test)]
mod blob_entry_kind_tests;
#[cfg(test)]
mod commit_info_from_details_tests;
#[cfg(test)]
mod config_setting_from_vcs_tests;
#[cfg(test)]
mod excludes_for_vcs_tests;
#[cfg(test)]
mod fetch_ref_outcome_from_fetch_tests;
#[cfg(test)]
mod folder_move_outcome_from_vcs_tests;
#[cfg(test)]
mod git_disk_usage_only_tests;
#[cfg(test)]
mod git_error_from_vcs_error_tests;
#[cfg(test)]
mod git_error_in_folder_tests;
#[cfg(test)]
mod git_new_tests;
#[cfg(test)]
mod git_version_tests;
#[cfg(test)]
mod hooked_commit_outcome_from_vcs_tests;
#[cfg(test)]
mod index_tree_from_outcome_tests;
#[cfg(test)]
mod into_git_error_tests;
#[cfg(test)]
mod label_for_vcs_tests;
#[cfg(test)]
mod listing_from_query_tests;
#[cfg(test)]
mod merge_rules_diagnostics_tests;
#[cfg(test)]
mod merge_rules_note_tests;
#[cfg(test)]
mod merge_tree_outcome_from_merge_tests;
#[cfg(test)]
mod nested_pins_from_vcs_tests;
#[cfg(test)]
mod no_nul_tests;
#[cfg(test)]
mod oid_from_revision_tests;
#[cfg(test)]
mod path_from_repo_tests;
#[cfg(test)]
mod path_kind_from_entry_kind_tests;
#[cfg(test)]
mod paths_from_changes_tests;
#[cfg(test)]
mod peeled_tree_tests;
#[cfg(test)]
mod push_outcome_from_vcs_tests;
#[cfg(test)]
mod ref_list_from_values_tests;
#[cfg(test)]
mod ref_moves_from_updates_tests;
#[cfg(test)]
mod ref_pushes_from_push_refs_tests;
#[cfg(test)]
mod replay_available_from_vcs_tests;
#[cfg(test)]
mod replay_outcome_from_vcs_tests;
#[cfg(test)]
mod signed_commit_from_vcs_tests;
#[cfg(test)]
mod signing_failure_error_tests;
#[cfg(test)]
mod status_paths_from_changes_tests;
#[cfg(test)]
mod tree_entry_blob_tests;
#[cfg(test)]
mod tree_entry_kind_from_revision_entry_kind_tests;
#[cfg(test)]
mod tree_with_paths_answer_from_vcs_tests;
#[cfg(test)]
mod union_tables_tests;
#[cfg(test)]
mod update_refs_outcome_from_move_tests;
#[cfg(test)]
mod usable_worktree_path_tests;
#[cfg(test)]
mod vcs_person_tests;
#[cfg(test)]
mod windows_form_tests;
#[cfg(test)]
mod with_backslashes_tests;
#[cfg(test)]
mod worktrees_from_siblings_tests;
