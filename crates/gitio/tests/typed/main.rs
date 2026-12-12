//! Real-git joins for typed operations.
#[path = "../support/mod.rs"]
mod support;
mod fixture;
mod is_sparse;
mod sparse_off;
mod folder_move_identical_untracked;
mod folder_move_receipts;
mod folder_named_in_error;
mod commit_with_hooks_refusal;
mod signed_commits;
mod hooks_path_setting;
#[cfg(unix)]
mod unavailable_reason;
mod tree_ish_writes;
mod worktrees;
mod realpath_forgiving;
mod worktree_add;
mod worktree_remove;
mod replay_available;
mod op_label;
mod object_bytes;
mod write_blob;
mod tree_of_files;
mod tree_of;
mod tree_entry_kind;
mod tree_with_blobs;
mod nested_pins;
