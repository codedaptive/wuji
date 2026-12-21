mod git_memory;
mod git_memory_add_remote;
mod git_memory_begin;
mod git_memory_fail_once;
mod git_memory_labels;
mod git_memory_lock;
mod git_memory_new;
mod git_memory_set_version;
mod history_changes;
mod impl_git_history;
mod impl_git_objects;
mod impl_git_refs;
mod impl_git_remote;
mod impl_git_repo;
mod object;
mod object_bytes;
mod patch_lines;
mod remote_push_outcome;
mod sha1;
mod store;
mod store_apply_refs;
mod store_blob_at;
mod store_commit_info;
mod store_commit_tree;
mod store_common_ancestor;
mod store_entry;
mod store_files;
mod store_history;
mod store_history_range;
mod store_insert;
mod store_merge_files;
mod store_object;
mod store_reachable;
mod store_receive_push;
mod store_record_label;
mod store_remote;
mod store_tree_of;
mod store_tree_of_files;
mod store_tree_with_blobs;
mod store_tree_with_paths_answered;
mod trailers;
mod valid_path;
mod with_trailers;

pub use git_memory::GitMemory;

#[cfg(test)]
mod git_memory_fail_once_tests;
#[cfg(test)]
mod git_memory_labels_tests;
#[cfg(test)]
mod git_memory_set_version_tests;
#[cfg(test)]
mod impl_git_history_tests;
#[cfg(test)]
mod impl_git_refs_tests;
#[cfg(test)]
mod impl_git_remote_tests;
#[cfg(test)]
mod impl_git_repo_tests;
#[cfg(test)]
mod patch_lines_tests;
#[cfg(test)]
mod sha1_tests;
#[cfg(test)]
mod store_apply_refs_tests;
