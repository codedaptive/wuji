// codechi:test zit
#[path = "../support/mod.rs"]
mod support;
mod fixture;
mod folder_move_identical_untracked;
mod folder_move_ignored;
mod folder_move_receipts;
mod folder_named_in_error;
mod commit_with_hooks_refusal;
mod signed_commits;
mod snapshot_tree_excluding_cone;
mod hooks_path_setting;
mod config_setting;
#[cfg(unix)]
mod unavailable_reason;
mod tree_ish_writes;
mod worktrees;
mod worktree_add;
mod sparse_files;
mod sparse_no_paths;
mod sparse_dropped_untracked;
mod worktree_remove;
mod worktree_remove_zero_head;
mod worktree_remove_modules;
mod worktree_prune_locked;
mod replay_available;
#[cfg(unix)]
mod fetch_ref_warning;
mod op_label;
mod object_bytes;
mod object_bytes_absent;
mod rev_parse;
mod update_refs;
mod write_blob;
mod tree_of_files;
mod tree_of;
mod tree_entry_kind;
mod tree_with_blobs;
mod merge_tree_union;
mod nested_pins;
mod at;
mod first_parent_list;
mod hooks_path;
mod is_ancestor;
mod output_chars;
mod path_kind;
mod disk_usage_only;
mod ls_remote;
mod push_unreachable;
mod range_diff_ranges;
mod remote_push_urls;
mod replay_union_driver_from_onto;
mod merge_tree_conflict_markers;
mod linked_worktree_reads_common_info_attributes;
mod merge_tree_line_merge_different_lines;
mod merge_tree_conflicted_gitlink;
#[cfg(unix)]
mod changed_files_space_and_newline_names;
mod changed_files_missing_commit_is_128;
mod snapshot_tree_excluding_plain_top_edit;

fn rows<T, const N: usize>(cases: [(&str, T); N], check: impl Fn(T) + std::panic::RefUnwindSafe)
where
    T: std::panic::UnwindSafe,
{
    let mut failed = Vec::new();
    for (name, case) in cases {
        if std::panic::catch_unwind(|| check(case)).is_err() {
            failed.push(name);
        } else {
            eprintln!("PASS row: {name}");
        }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
