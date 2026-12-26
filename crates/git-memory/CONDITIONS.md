# git-memory conditions

## GitMemory::new

- Start with no recorded labels — src/git_memory_labels_tests.rs::labels
- Start the top worktree on refs/heads/main with no commit yet — src/store_head_tests.rs::head
- Hold no file system by default — src/git_memory_with_files_tests.rs::git_memory_with_files

## GitMemory::with_files

- Let a handle opened by at read files written through the original handle on the supplied file system — src/git_memory_with_files_tests.rs::git_memory_with_files
- Register the top under its real path, so a top named through a symlinked parent answers as its real path — src/git_memory_with_files_tests.rs::with_files_registers_the_top_under_its_real_path

## GitMemory::fail_once

- Only the next call to the named fallible method returns the supplied error — git_memory_fail_once_tests.rs::fail_once

## GitMemory::fail_once_after

- Let the method's next `skip` calls run normally, then fail the one after with the supplied error, once — src/git_memory_fail_once_after_tests.rs::fail_once_after
- Leave every other method unaffected throughout — src/git_memory_fail_once_after_tests.rs::fail_once_after

## GitMemory::fail_once_at

- Fail once on the next call of the method whose path argument equals the given path — src/git_memory_fail_once_at_tests.rs::fail_once_at
- Let calls on other paths run normally without consuming the failure — src/git_memory_fail_once_at_tests.rs::fail_once_at
- Answer IndexTreeError::Git with the supplied error for index_tree at the path — src/git_memory_fail_once_at_tests.rs::fail_once_at
- Leave a plain fail_once on the same method firing on any path — src/git_memory_fail_once_at_tests.rs::fail_once_at
- Leave other methods on the same path unaffected — src/git_memory_fail_once_at_tests.rs::fail_once_at

## GitMemory::move_ref_before

- Move the named ref to the given commit before the method's next call runs, so that call sees the moved ref — src/git_memory_move_ref_before_tests.rs::move_ref_before
- Let the method's next `skip` calls see the old ref, then move it, once — src/git_memory_move_ref_before_tests.rs::move_ref_before
- Delete the ref when the target is None — src/git_memory_move_ref_before_tests.rs::move_ref_before
- Make a compare-and-swap update_refs against the earlier id answer Stale for that ref — src/git_memory_move_ref_before_tests.rs::move_ref_before
- Leave read_ref answers unchanged until the named method is called — src/git_memory_move_ref_before_tests.rs::move_ref_before
- Fire on a handle other than the one it was set on, since the store is shared — src/git_memory_move_ref_before_tests.rs::move_ref_before

## GitMemory::set_version

- Make version answer the set version from every folder handle — git_memory_set_version_tests.rs::set_version

## GitMemory::keep_emptied

- Make replay keep the commits it empties — src/git_memory_keep_emptied_tests.rs::keep_emptied

## GitMemory::make_bare

- Make toplevel refuse at the store top, while a linked folder still answers its own top — src/git_memory_make_bare_tests.rs::make_bare
- Make common_dir and git_dir at the store top answer the store folder itself — src/store_common_dir_tests.rs::common_dir, src/store_git_dir_tests.rs::git_dir_bare
- Place a linked folder's admin directory at <store>/worktrees/<name>, in git_dir and worktree_list alike — src/store_git_dir_tests.rs::git_dir_bare, src/store_admin_dir_tests.rs::admin_dir_bare, src/store_worktree_list_tests.rs::worktree_list_bare
- Make hooks_path answer <store>/hooks from either folder — src/impl_git_repo_tests.rs::hooks_path

## GitMemory::labels

- Return successful labelled writes in order, excluding stale and unlabelled writes — git_memory_labels_tests.rs::labels
- Read back a successful labelled push on the sending repository — git_memory_labels_tests.rs::labels

## GitMemory::add_remote

- Register a stand-in as a remote by name — wuji-api contract::remote::fetch_ref_copies_a_ref

## GitMemory::mark_ignored

- Mark an untracked file or a directory and its descendants as ignored — src/git_memory_mark_ignored_tests.rs::mark_ignored
- Reject a folder that is not a worktree — src/git_memory_mark_ignored_tests.rs::mark_ignored
- Reach a worktree named through a symlinked parent at its real path — src/git_memory_mark_ignored_tests.rs::mark_ignored

## GitMemory::tree_of_entries

- Write each entry with its given kind, giving a different tree ID for each kind — src/git_memory_tree_of_entries_tests.rs::tree_of_entries
- Refuse a Folder kind with “invalid file: <path>” — src/git_memory_tree_of_entries_tests.rs::tree_of_entries

## GitMemory::zero_head

- Detach only the named worktree at an all-zero HEAD, whether top or linked — src/git_memory_zero_head_tests.rs::zero_head
- Reject a folder that is not a worktree — src/git_memory_zero_head_tests.rs::zero_head
- Reach a worktree named through a symlinked parent at its real path — src/git_memory_zero_head_tests.rs::zero_head

## GitMemory::mark_unmerged

- Accumulate unmerged paths in sorted order without duplicates across calls — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- Reject a folder that is not a worktree — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- Reach a worktree named through a symlinked parent at its real path — src/git_memory_mark_unmerged_tests.rs::mark_unmerged

## GitMemory::plant_nested_pin

- Plant a pin answered by nested_pins in that folder only — src/store_nested_pins_tests.rs::nested_pins
- Reject a folder that is not a worktree — src/git_memory_plant_nested_pin_tests.rs::plant_nested_pin
- Reach a worktree named through a symlinked parent at its real path — src/git_memory_plant_nested_pin_tests.rs::plant_nested_pin

## GitMemory::replay_unavailable

- Make replay_available answer false on every later call, from every folder handle — src/git_memory_replay_unavailable_tests.rs::replay_unavailable
- Let an injected fail_once error on replay_available answer first — src/git_memory_replay_unavailable_tests.rs::replay_unavailable

## GitMemory::unreadable_answer

- Make only the next tree_with_paths_answered call answer Unreadable with the supplied message — src/git_memory_unreadable_answer_tests.rs::unreadable_answer

## GitMemory::refuse_commit

- Make every later commit_with_hooks call answer Refused with the supplied refusal and write no commit object — src/git_memory_refuse_commit_tests.rs::refuse_commit

## GitMemory::folder_key

- Look a folder up through a symlinked parent by its real path (unix) — wuji-api contract::folder::a_folder_through_a_symlinked_parent_answers_as_its_real_path
- Answer an existing folder below a registered worktree, named through a symlinked parent, as the longest registered folder above its real path (unix) — wuji-api contract::folder::a_linked_subfolder_through_a_link_answers_its_linked_folder
- Name the path as given when the folder is missing — src/git_memory_folder_key_tests.rs::folder_through_symlink
- Route each folder writer called on an existing subfolder of a linked worktree to that worktree — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitMemory::worktree_key

- Look a worktree up by the path as given or its real path, never by a folder above it (unix) — wuji-api contract::folder::worktree_remove_of_a_linked_subfolder_is_refused
- Answer a worktree named through a symlinked parent as the real worktree (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::head

- Refuse an all-zero detached HEAD with gitio’s `-c diff.autoRefreshIndex=false status --porcelain=v2 --branch -z --untracked-files=no --no-renames --ignore-submodules=all`, status 128 and “fatal: bad object HEAD” without a trailing newline — src/git_memory_zero_head_tests.rs::zero_head
- Answer a folder named through a symlinked parent with the real folder's branch and commit (unix) — wuji-api contract::folder::a_folder_through_a_symlinked_parent_answers_as_its_real_path
- Return the full branch ref and no commit before the first ref update — src/store_head_tests.rs::head
- Return the same branch and its commit after the ref update — src/store_head_tests.rs::head

## GitFolder::put_on_branch

- Reject a short ref name as not a full ref name — src/store_put_on_branch_tests.rs::put_on_branch
- Report a missing full ref by name — src/store_put_on_branch_tests.rs::put_on_branch
- Attach HEAD to the existing branch at its commit — src/store_put_on_branch_tests.rs::put_on_branch
- Record the supplied label once for the successful switch — src/store_put_on_branch_tests.rs::put_on_branch
- Leave the ref list and empty index unchanged — src/store_put_on_branch_tests.rs::put_on_branch
- Called on an existing subfolder of a linked worktree, put that worktree on the branch — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Resolve the top worktree's HEAD from another folder handle — src/store_put_on_branch_tests.rs::put_on_branch
- Advertise that commit as HEAD when the other handle is a remote — src/store_put_on_branch_tests.rs::put_on_branch
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::status_paths

- Omit ignored untracked paths but keep edits to marked tracked files — src/git_memory_mark_ignored_tests.rs::mark_ignored
- Report each unmerged path only in conflicted, sorted — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- List an unmerged path only as conflicted — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Leave an ignored file or folder out of untracked — wuji-api contract::folder::ignored_path_is_left_out_of_status
- Refuse with “git-memory holds no files: status_paths needs a FileSystem” when no file system is attached — src/git_memory_with_files_tests.rs::git_memory_with_files
- Keep the parent clean when only a nested worktree has new files — src/store_status_paths_tests.rs::status_paths
- Refuse an all-zero HEAD with `-c diff.autoRefreshIndex=false status --porcelain=v2 -z --untracked-files=all --no-renames`, status 128 and “fatal: bad object HEAD” — src/store_status_paths_tests.rs::status_paths
- Report both unstaged and staged edits as changed — src/store_status_paths_tests.rs::status_paths
- Report a present, edited tracked file outside the cone as changed — src/store_status_paths_tests.rs::status_paths
- Report a missing tracked file as changed unless sparse checkout excludes it — src/store_status_paths_tests.rs::status_paths
- List untracked paths separately in sorted order — src/store_status_paths_tests.rs::status_paths
- Treat a local file absent from the index as untracked even when it matches HEAD — src/store_status_paths_tests.rs::status_paths
- Report a path HEAD has and the index lacks as changed, and as untracked too while its file is in the folder — src/store_status_paths_tests.rs::status_paths
- Report no conflicts for these edits, deletions and untracked files — src/store_status_paths_tests.rs::status_paths
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Report a mode-only change between HEAD, the index and the folder, a file replaced by a link, and list an untracked link (unix) — wuji-api contract::folder::status_paths_sees_mode_and_link_changes
- Report a plain file holding a tracked link's text as changed (a type change), and the link itself as clean (unix) — wuji-api contract::folder::status_paths_reports_a_plain_file_holding_a_link_text_changed
- Keep a tracked link whose target holds "/", written through the tree, clean on every OS — wuji-api contract::folder::status_paths_keeps_a_link_with_a_slash_target_clean
- Keep the index mode for a folder file on Windows, so a plain file under an executable entry is clean (windows; Nagatha's Windows run) — wuji-api contract::folder::status_paths_on_windows_keeps_the_index_mode
- List a link in the working folder as untracked — src/store_status_paths_tests.rs::status_paths
- Report a dropped or staged exec bit and a file replaced by a link as changed, and keep an executable as written clean (unix) — src/store_status_paths_tests.rs::status_paths
- Keep a tracked link as written clean (unix) — src/store_status_paths_tests.rs::status_paths
- Report a plain file holding a tracked link's text as changed (a type change) (unix) — src/store_status_paths_tests.rs::status_paths

## GitFolder::path_kind

- Distinguish a folder from a file in the tree — src/store_path_kind_tests.rs::path_kind
- Return no match for a missing path, a parent step or a doubled slash — src/store_path_kind_tests.rs::path_kind
- Reject an empty path, a trailing slash or an embedded NUL — src/store_path_kind_tests.rs::path_kind

## GitFolder::index_tree

- Return IndexTreeError::Unmerged naming each unmerged path once in sorted order — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- Refuse an unmerged index as Unmerged naming the path — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Return Git's empty tree ID for a new index — src/store_index_tree_tests.rs::index_tree
- Make the empty tree readable as zero bytes — src/store_index_tree_tests.rs::index_tree
- Return the error injected by fail_once as IndexTreeError::Git — src/impl_git_folder_tests.rs::impl_git_folder
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Return the tree set_index wrote through an existing subfolder of the linked worktree — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::set_index

- Clear unmerged paths when replacing the index — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- Set the index to the supplied tree or the tree of the supplied commit — src/store_set_index_tests.rs::set_index
- Reject an unknown object ID — src/store_set_index_tests.rs::set_index
- Leave local file contents unchanged — src/store_set_index_tests.rs::set_index
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Called on an existing subfolder of a linked worktree, replace that worktree's index — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::folder_move_with_receipts

- Replace an ignored untracked obstruction with the target and leave unrelated ignored files untouched — src/git_memory_mark_ignored_tests.rs::mark_ignored
- Refuse an unmerged index before removing receipts or changing files or the index with `read-tree --no-sparse-checkout -n -m -u --end-of-options <old> <new>`, status 128 and only “fatal: You need to resolve your current index first” — src/git_memory_mark_unmerged_tests.rs::mark_unmerged
- Refuse to move over an unmerged index with code 128 — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Update clean tracked files, add new files and delete files absent from the target — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Set the index to the target on success and keep the original index on refusal — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Leave the branch and HEAD commit unchanged on success or refusal — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Report all blocking edits in sorted order without applying unrelated additions or deletions — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- On a successful retry, write the incoming receipt and clear the removed receipt — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- On a blocked retry, clear both receipts without writing the incoming replacement — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Outside the cone, leave ordinary files alone but clear both retry receipts — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- In a sparse folder, update or refuse top-level files as inside the cone — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Preserve a local edit when the target content is already staged — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Keep a locally recreated receipt after a staged deletion when no retry is needed — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Refuse a conflicting staged edit or staged deletion without changing the index or file — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Refuse to overwrite an edited tracked receipt — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Refuse to update a missing tracked file but accept its deletion — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Stage an identical untracked file but refuse a differing one unless it is a receipt — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Replace a differing untracked receipt with the target bytes in the index and worktree — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a mode-only move, leaving the file runnable and held by the index, and refuse an untracked file with the same bytes and another mode (unix) — wuji-api contract::folder::folder_move_writes_a_mode_only_change
- Move a mode-only change, leaving the file runnable with the same bytes and the index holding ExecutableFile — src/store_folder_move_with_receipts_tests.rs::folder_move_with_receipts
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## GitFolder::write_blob_paths

- Write selected blobs from a tree or commit to the index and worktree even outside sparse coverage — src/store_write_blob_paths_tests.rs::write_blob_paths
- Preserve unrelated index entries — src/store_write_blob_paths_tests.rs::write_blob_paths
- Leave the index and local bytes unchanged for an empty path list — src/store_write_blob_paths_tests.rs::write_blob_paths
- Report a missing path, folder or parent traversal as not in the tree without applying earlier paths — src/store_write_blob_paths_tests.rs::write_blob_paths
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write an executable entry as a runnable file (unix) — wuji-api contract::folder::write_blob_paths_writes_an_executable_runnable
- Keep an unrelated link entry's mode in the index when writing an executable entry — src/store_write_blob_paths_tests.rs::write_blob_paths
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Called on an existing subfolder of a linked worktree, read and write each path below the subfolder (`b` from `sub` as `sub/b`), as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::snapshot_tree_excluding

- Capture edits, additions and deletions inside the cone, including top-level files and files directly inside parents of listed paths — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- For non-excluded files, keep base contents despite local edits only outside the cone — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Keep base files under an excluded folder at their base value, and leave out new files under a folder of that name at the top and at any depth, never a file named like the folder — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Leave out an untracked path marked with mark_ignored while taking a tracked one — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Leave out an untracked ignored path while keeping a tracked file under the same ignore — wuji-api contract::folder::snapshot_tree_excluding_leaves_out_an_untracked_ignored_path
- Exclude an exact path without excluding siblings or descendants — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Leave the index unchanged and HEAD without a commit — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Report the invalid folder exclude for empty or absolute paths, dot or parent steps, trailing or doubled slashes and NUL bytes — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Refuse with “git-memory holds no files: snapshot_tree_excluding needs a FileSystem” when no file system is attached — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Keep the kinds of a base executable and link on disk, and take a new executable file as ExecutableFile (unix) — wuji-api contract::folder::snapshot_tree_excluding_keeps_executable_and_link_entries
- Keep the base kind of a link, an edited executable, and excluded or out-of-cone executables, and take a new runnable file as ExecutableFile (unix) — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Snapshot a plain file replacing a tracked link, whether it holds the link's target text or other bytes, as File on Unix, retaining Link when the walk supplies no mode — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding
- Store a link whose target holds a backslash as written on Unix and with each backslash turned into a slash off Unix, as git for Windows reads it — src/store_snapshot_tree_excluding_tests.rs::snapshot_tree_excluding

## GitFolder::commit_with_hooks

- Return Committed with the same commit ID as commit_tree — src/store_commit_with_hooks_tests.rs::commit_with_hooks
- Preserve the supplied message including blank lines and a final newline — src/store_commit_with_hooks_tests.rs::commit_with_hooks
- Answer Refused with the set hook, code and output and make no commit — src/git_memory_refuse_commit_tests.rs::refuse_commit; wuji-api contract::folder::commit_with_hooks_with_a_refusing_hook_is_refused

## GitFolder::is_sparse

- Report a new worktree as not sparse — src/store_is_sparse_tests.rs::is_sparse
- Report a folder as sparse only when its index holds a tracked file outside the cone, so an unborn branch with no index is not sparse even after sparse_set — src/store_is_sparse_tests.rs::is_sparse
- Report a folder as not sparse after sparse_set or sparse_add on an all-zero HEAD without an index, keeping the stored list, and as sparse once the folder has an index holding a file outside the cone — src/store_is_sparse_tests.rs::is_sparse
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Report a cone covering every tracked path as not sparse — wuji-api contract::folder::is_sparse_false_when_the_cone_covers_every_path

## GitFolder::sparse_add

- Write newly covered files from the index and keep the worktree clean — src/store_sparse_add_tests.rs::sparse_add_files
- Merge new paths with existing paths in sorted order without duplicates — src/store_sparse_add_tests.rs::sparse_add
- Keep the stored paths as they are and add the new ones beside them, so a stored `src/` still covers only the top of src — src/store_sparse_add_tests.rs::sparse_add_files
- Store the added paths as git does: repeated and trailing `/` collapsed, `.` parts dropped, `..` resolved (a last `.` or `..` part leaves a trailing `/`), spaces and tabs at the ends trimmed, a path that resolves to the top dropped, a path under a listed path dropped — src/store_sparse_add_tests.rs::sparse_add, src/sparse_normalize_tests.rs::sparse_normalize_rows
- Refuse with `sparse-checkout add -- <paths...>` and code 128, changing nothing, a path starting with `/` or `!` or holding `*?[]` with git's `specify directories rather than patterns` text, and then a path that climbs above the top with `fatal: could not normalize path <path>` — src/store_sparse_add_tests.rs::sparse_add
- Refuse an empty path, a path starting with `-` or a path holding a line break or NUL as `not a usable path: <path quoted>` without args, an exit code or partial additions, before checking that the folder is sparse — src/store_sparse_add_tests.rs::sparse_add
- Refuse a folder that is not sparse with `sparse-checkout add -- <paths...>` in supplied order, code 128 and `fatal: no sparse-checkout to add to` without a trailing newline, changing nothing — src/store_sparse_add_tests.rs::sparse_add
- On an all-zero HEAD, merge and store the normalized, sorted, distinct paths successfully; write newly covered files with an index and write nothing without one — src/store_sparse_add_tests.rs::sparse_add_zero_head
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — src/store_sparse_add_tests.rs::sparse_add
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- Called on an existing subfolder of a linked worktree, add each path below the subfolder to that worktree's cone, as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::sparse_list

- Return code 128 and name the folder when it is not sparse — src/store_sparse_list_tests.rs::sparse_list
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- List the linked worktree's paths as set and added through its subfolder — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::sparse_off

- Turn off sparse checkout after paths have been set — src/store_sparse_off_tests.rs::sparse_off
- Write every file the cone left out from the index, keeping local edits and files deleted inside the cone, and leave the index unchanged — src/store_sparse_off_tests.rs::sparse_off
- Leave a folder that is already whole as it is — src/store_sparse_off_tests.rs::sparse_off
- Fill a folder with no index whole from HEAD before turning sparse checkout off — src/store_sparse_off_tests.rs::sparse_off
- Refuse when the handle holds no file system, naming sparse_off — src/store_sparse_off_tests.rs::sparse_off
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write an executable file from outside the cone back as runnable — src/store_sparse_off_tests.rs::sparse_off
- Restore an absent link outside the cone but preserve an edited dangling link — src/store_sparse_off_tests.rs::sparse_off
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## GitFolder::sparse_set

- On an unborn branch, change only the sparse list — src/store_sparse_set_tests.rs::sparse_set
- On an all-zero HEAD with an index, replace the normalized, sorted, distinct list successfully, write missing cone files from the index, keep top-level files and remove clean files outside the cone — src/store_sparse_set_tests.rs::sparse_set
- On an all-zero HEAD without an index, store the normalized, sorted, distinct list before refusing with `read-tree -m -u HEAD`, status 128 and `fatal: failed to unpack tree object HEAD` without a trailing newline — src/store_sparse_set_tests.rs::sparse_set
- Initialize an absent index from HEAD and write missing cone files from the index — src/store_sparse_set_tests.rs::sparse_set_files
- Keep edited files outside the cone and report them as changed — src/store_sparse_set_tests.rs::sparse_set_files
- Remove clean files leaving the cone and prune their empty directories without changing the index — src/store_sparse_add_tests.rs::sparse_add_files
- Replace the existing paths with the normalized, sorted, distinct supplied paths — src/store_sparse_set_tests.rs::sparse_set
- Normalize the paths as git does before storing them: repeated and trailing `/` collapsed, `.` parts dropped, `..` resolved (a last `.` or `..` part leaves a trailing `/`), spaces and tabs at the ends trimmed, a path that resolves to the top dropped, a path under a listed path dropped — src/store_sparse_set_tests.rs::sparse_set, src/sparse_normalize_tests.rs::sparse_normalize_rows
- Refuse with `sparse-checkout set --cone -- <paths...>` and code 128, changing nothing, a path starting with `/` or `!` or holding `*?[]` with git's `specify directories rather than patterns` text, and then a path that climbs above the top with `fatal: could not normalize path <path>` — src/store_sparse_set_tests.rs::sparse_set
- Match the files against the normalized paths, so `./src` covers `src/a` — wuji-api contract::folder::sparse_set_normalizes_the_paths
- Refuse an empty path, a path starting with `-` or a path holding a line break or NUL as `not a usable path: <path quoted>` without an exit code or a change to the existing paths — src/store_sparse_set_tests.rs::sparse_set
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Remove a clean link that falls out of the cone (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — src/store_sparse_set_tests.rs::sparse_set
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- Called on an existing subfolder of a linked worktree, set that worktree's cone with each path below the subfolder (`one` from `sub` as `sub/one`), as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::nested_pins

- Return no pins for the initial worktree — src/store_nested_pins_tests.rs::nested_pins
- Reject an unknown folder — src/store_nested_pins_tests.rs::nested_pins
- Answer the pins planted in a folder, each path once, a re-planted path replacing its pin — src/store_nested_pins_tests.rs::nested_pins
- Order the pins by the path's bytes, as git does — src/store_nested_pins_tests.rs::nested_pins
- Answer a pinned linked folder its pin and the top none — wuji-api contract::folder::nested_pins_answers_a_pinned_folder
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::worktree_add

- Register the worktree under its real path — src/git_memory_folder_key_tests.rs::folder_through_symlink
- Resolve a relative worktree path against the handle's folder and accept an existing empty folder — src/store_worktree_add_tests.rs::worktree_add
- Create the named branch at the commit and attach HEAD to its full ref — src/store_worktree_add_tests.rs::worktree_add
- Detach HEAD at the commit when no branch is supplied — src/store_worktree_add_tests.rs::worktree_add
- Create an empty folder with sparse checkout off, an empty index and every HEAD path reported changed — src/store_worktree_add_tests.rs::worktree_add
- Refuse an existing branch, an empty name, a leading dash or a name containing NUL, newline, carriage return or two consecutive dots — src/store_worktree_add_tests.rs::worktree_add
- Distinguish an existing worktree from a file or nonempty folder and name the blocked path — src/store_worktree_add_tests.rs::worktree_add
- Identify a supplied tree ID as not a commit — src/store_worktree_add_tests.rs::worktree_add
- On refusal return no exit code and preserve worktree records, refs, folder entries and existing file contents — src/store_worktree_add_tests.rs::worktree_add

## GitFolder::worktree_list

- List a worktree with an all-zero HEAD as detached with no branch or commit — src/git_memory_zero_head_tests.rs::zero_head
- Mark a linked worktree whose folder is gone, or whose parent is a plain file, as prunable and keep its entry; a present folder is not prunable — wuji-api contract::folder::worktree_list_marks_a_gone_folder_prunable
- Judge prunable on the root with links followed: a worktree added through a symlinked parent, and a removed folder replaced by a link that resolves, are not prunable (unix) — wuji-api contract::folder::worktree_list_judges_prunable_through_links
- List a worktree added through a symlinked parent at its real path, not prunable — src/git_memory_folder_key_tests.rs::folder_through_symlink
- List the top worktree first on refs/heads/main with no commit or separate admin directory — src/store_worktree_list_tests.rs::worktree_list
- List linked worktrees in path order with their commit and either a full branch ref or detached status — src/store_worktree_list_tests.rs::worktree_list
- Locate each linked admin directory under the top worktree's .git/worktrees by its admin name: the base name, or the base name plus a number when that name is taken, recorded at worktree_add — src/store_worktree_list_tests.rs::worktree_list
- Two linked folders with one base name get Git's numbered admin names — src/store_admin_dir_tests.rs::admin_dir
- Mark neither the top nor linked worktrees as bare in a store not made bare — src/store_worktree_list_tests.rs::worktree_list
- In a bare store mark only the first entry bare, place linked admin directories under <store>/worktrees and leave every other field unchanged — src/store_worktree_list_tests.rs::worktree_list_bare
- Answer each record with prunable false when no file system is attached — src/store_worktree_list_tests.rs::worktree_list_without_files
- Mark a worktree prunable when the file system answers an error for its folder — src/store_worktree_list_tests.rs::worktree_list

## GitFolder::worktree_remove

- Refuse removal without force before filling a worktree with HEAD files — src/store_worktree_remove_tests.rs::worktree_remove
- Refuse to remove the main worktree with code 128 even with force, as "fatal: '<path>' is a main working tree" — src/store_worktree_remove_tests.rs::worktree_remove
- Without force, report code 128 and "fatal: '<path>' contains modified or untracked files, use --force to delete it" for modified or untracked files while preserving their contents and HEAD — src/store_worktree_remove_tests.rs::worktree_remove
- Remove the folder and registration for a filled, clean worktree or a forced dirty worktree — src/store_worktree_remove_tests.rs::worktree_remove
- Keep the removed worktree's branch at its commit — src/store_worktree_remove_tests.rs::worktree_remove
- Refuse with code 128 and "fatal: '<path>' is not a working tree" on a second removal — src/store_worktree_remove_tests.rs::worktree_remove
- Refuse with code 128 and "fatal: '<path>' is not a working tree" a present folder no worktree is registered at — wuji-api contract::folder::worktree_remove_of_an_unregistered_folder_is_refused
- Without force, drop the registration and free the admin name when the folder is absent, keeping the branch at its commit — src/store_worktree_remove_tests.rs::worktree_remove_of_an_absent_folder
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::worktree_fill

- Leave the folder absent when HEAD has no commit — src/store_worktree_fill_tests.rs::worktree_fill
- Refuse an all-zero HEAD with `read-tree --reset --no-sparse-checkout HEAD`, status 128 and “fatal: failed to unpack tree object HEAD” — src/store_worktree_fill_tests.rs::worktree_fill
- Write every file of HEAD whatever the sparse list says, over local edits, and keep the list — src/store_worktree_fill_tests.rs::worktree_fill
- Set the index to the full tree and leave status clean — src/store_worktree_fill_tests.rs::worktree_fill
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::maintenance

- Return success on a fresh repository — src/store_maintenance_tests.rs::maintenance

## in_cone

- Include every path when sparse checkout is off — src/in_cone_tests.rs::in_cone
- Include files directly inside any parent folder of a listed path — src/in_cone_tests.rs::in_cone
- Include top-level files and selected subtrees but not similarly named siblings — src/in_cone_tests.rs::in_cone

## check_paths

- Accept no paths and valid paths — src/check_paths_tests.rs::check_paths_names_the_first_invalid_path
- Refuse with no exit code, naming the first path that is empty, starts with `-` or holds `\n`, `\r` or NUL as `not a usable path: <path quoted>`, and accept every other path — src/check_paths_tests.rs::check_paths_names_the_first_invalid_path

## covered

- Cover every path without sparse filtering and none with an empty selection — src/covered_tests.rs::covered
- Match selected paths and descendants but not ancestors or siblings sharing only a name prefix — src/covered_tests.rs::covered

## walk_folder

- Return no entries for an absent folder — src/walk_folder_tests.rs::walk_folder
- Return relative paths, each entry's kind and bytes, skipping the top .git directory but keeping a nested .git file — src/walk_folder_tests.rs::walk_folder
- Give a runnable file as ExecutableFile and any other as File on unix, and neither kind elsewhere — src/walk_folder_tests.rs::walk_folder
- Give a link to a file, a folder or nothing as Link with its target text as the bytes — src/walk_folder_tests.rs::walk_folder
- Give a link's target with each "\" read back as "/" off unix, and its bytes unchanged on unix — src/walk_folder_tests.rs::walk_folder
- Skip named files and whole subtrees without skipping siblings with a shared prefix — src/walk_folder_tests.rs::walk_folder
- Skip a folder of a named folder name at the top and at any depth, keeping a folder whose name only starts with it and a file named like it — src/walk_folder_tests.rs::walk_folder

## under_folder_named

- Match a path under a folder of the name, one or more path parts, at the top and at any depth, including a folder key with a trailing slash — src/under_folder_named_tests.rs::under_folder_named
- Never match a path equal to the name, a folder whose name only starts or ends with it, or any path when no names are given — src/under_folder_named_tests.rs::under_folder_named

## io_refusal

- Refuse with the path and the io error text and no exit code — src/io_refusal_tests.rs::io_refusal

## same_mode

- Take the index kind when the walk gives no mode — src/same_mode_tests.rs::same_mode
- Count a plain file as a different kind from a link entry — src/same_mode_tests.rs::same_mode
- Otherwise require the walked kind to equal the entry's kind — src/same_mode_tests.rs::same_mode

## Store::blob_bytes

- Give a blob's bytes and refuse any other object as not a blob, naming its ID — src/store_blob_bytes_tests.rs::blob_bytes

## Store::files

- List every file of every kind, nested ones included, with its blob ID — src/store_files_tests.rs::files

## Store::folder_move_plan

- Plan a write for a mode-only change — src/store_folder_move_plan_tests.rs::folder_move_plan
- Refuse an untracked file with the same bytes and another mode (unix), and take one with the same bytes and mode — src/store_folder_move_plan_tests.rs::folder_move_plan
- Refuse to overwrite a plain file replacing a tracked link even when its bytes match the link target (unix) — src/store_folder_move_plan_tests.rs::folder_move_plan
- Refuse a tracked slash link read back from disk with a backslash on Unix, and write it as clean off Unix, where the backslash reads as a slash — src/store_folder_move_plan_tests.rs::folder_move_plan

## Store::merge_files

- Take a mode-only change cleanly and leave an unchanged file clean — src/store_merge_files_tests.rs::merge_files
- Report a content change against a mode change as conflicted, keeping ours in the tree — src/store_merge_files_tests.rs::merge_files

## Store::sparse_write

- Write an in-cone ExecutableFile as runnable — src/store_sparse_write_tests.rs::sparse_write
- Write an in-cone link and remove it when its target matches the blob and it falls outside the cone — src/store_sparse_write_tests.rs::sparse_write
- Keep an edited dangling link when its path enters the cone — src/store_sparse_write_tests.rs::sparse_write
- Keep an out-of-cone plain file holding a link entry's target text (a type change) — src/store_sparse_write_tests.rs::sparse_write
- Keep an out-of-cone link whose target text equals a file entry's bytes (a type change) — src/store_sparse_write_tests.rs::sparse_write

## Store::tracked_files

- Give no paths for a folder without an index and the index's paths for one with it — src/store_tracked_files_tests.rs::tracked_files

## write_file

- Write the bytes, creating missing parent folders — src/write_file_tests.rs::write_file
- Write an ExecutableFile as runnable and a File as not runnable (unix) — src/write_file_tests.rs::write_file
- Write a Link as a symbolic link naming the blob's target, not a file containing the target text — src/write_file_tests.rs::write_file

## write_tree

- Write every file in the tree — src/write_tree_tests.rs::write_tree
- Write an ExecutableFile entry as runnable and a File entry as not runnable — src/write_tree_tests.rs::write_tree

## Store::folder

- Refuse a HEAD lookup for an unregistered folder and name the path as not a worktree — src/store_folder_tests.rs::folder

## Store::folder_mut

- Refuse to turn off sparse checkout for an unregistered folder and name the path as not a worktree — src/store_folder_mut_tests.rs::folder_mut

## Store::nested_folders

- List descendant worktrees at every depth relative to the requested folder — src/store_nested_folders_tests.rs::nested_folders
- Omit the folder itself and siblings that share its name prefix — src/store_nested_folders_tests.rs::nested_folders

## GitRemote::fetch_ref

- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- Copy the source ref and its objects — wuji-api contract::remote::fetch_ref_copies_a_ref
- Report MissingSource for a missing remote ref — wuji-api contract::remote::fetch_ref_missing_source

## GitRemote::ls_remote

- List HEAD and all remote refs without patterns — src/impl_git_remote_tests.rs::ls_remote
- List no HEAD entry when the remote's HEAD is all-zero — src/impl_git_remote_tests.rs::ls_remote
- Match a pattern as git ls-remote does, wuji_types::wildmatch of `*/<pattern>` against `/<refname>` with pathname false: `*` crosses `/`, `?` and `[...]` match one character, an exact pattern matches only at a whole tail path boundary — src/impl_git_remote_tests.rs::ls_remote, src/ref_pattern_matches_tests.rs::ref_pattern_matches_rows
- List every ref under a glob at any depth, not a sibling sharing its prefix, and only the named ref for an exact pattern — wuji-api contract::remote::ls_remote_glob_lists_the_refs_under_it
- Return an empty list for no match — src/impl_git_remote_tests.rs::ls_remote
- Report code 128 for an unknown remote — src/impl_git_remote_tests.rs::ls_remote
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- Answer git's unreachable text for an unknown name at code 128 and git's “error: No such remote '<name>'” at code 2 — src/store_remote_tests.rs::remote_answers_gits_text_for_an_unknown_name

## GitRemote::push_labelled

- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- Create the remote ref with its objects — wuji-api contract::remote::push_labelled_sets_a_ref
- Report UpToDate for an unchanged ref — wuji-api contract::remote::push_labelled_up_to_date
- Refuse a stale lease and keep the remote ref — wuji-api contract::remote::push_labelled_stale_lease_is_refused
- Leave all remote refs unchanged on one atomic refusal — wuji-api contract::remote::push_labelled_atomic_one_refused_refuses_all
- Create a remote ref beside a matching same-id guard in an atomic push — wuji-api contract::remote::push_labelled_atomic_same_id_guard_pushes_both
- Refuse both requests and leave the remote unchanged when the same-id guard is stale — wuji-api contract::remote::push_labelled_atomic_same_id_guard_stale_refuses_all
- Regression guard only (git-memory keeps no remote-tracking refs): no local ref under refs/remotes/ appears or moves when a ref is refused by a stale lease or as non-fast-forward, or when an atomic push with one ref refused lands none — wuji-api contract::remote::push_labelled_refused_moves_no_tracking_ref

## GitRemote::remote_push_urls

- Return the registered remote folder — src/impl_git_remote_tests.rs::remote_push_urls
- Report code 2 for an unknown remote — src/impl_git_remote_tests.rs::remote_push_urls

## sha1

- Hash empty and nonempty input to lowercase SHA-1 hex — sha1_tests.rs::published_vectors

## GitRepo::toplevel

- Return the absolute repository root — wuji-api contract::repo::toplevel_is_the_repository_folder
- Answer the top of the handle's own worktree; a linked folder answers itself — src/store_toplevel_tests.rs::toplevel, wuji-api contract::folder::linked_toplevel_is_its_own_folder
- A subfolder answers its nearest worktree's top, and a linked folder named through a symlinked parent answers its real path — src/store_toplevel_tests.rs::toplevel
- Refuse a folder outside every worktree with `rev-parse --show-toplevel`, code 128 and “fatal: not a git repository” — src/store_toplevel_tests.rs::toplevel
- At the top of a bare store refuse with git's `rev-parse --show-toplevel`, status 128 and “fatal: this operation must be run in a work tree” — src/git_memory_make_bare_tests.rs::make_bare

## GitRepo::git_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir
- Holding a FileSystem, refuse any folder that is not an existing directory with "no folder at", the worktree root (the top or a linked worktree's folder) included; holding none, answer as for an existing subfolder — src/store_git_dir_tests.rs::git_dir, wuji-api contract::repo::git_dir_of_a_missing_folder_is_no_folder
- A linked worktree answers its admin directory — src/store_git_dir_tests.rs::git_dir, wuji-api contract::folder::git_dir_of_a_linked_worktree_is_its_admin_dir
- A subfolder answers with its nearest worktree's Git directory — src/store_git_dir_tests.rs::git_dir
- An existing subfolder of a linked worktree, named through a symlinked parent, answers the linked worktree's admin directory (unix) — wuji-api contract::folder::a_linked_subfolder_through_a_link_answers_its_linked_folder
- Refuse a folder outside every worktree: code 128 "fatal: not a git repository" for an existing folder, "no folder at" for a missing one — src/store_git_dir_tests.rs::git_dir, wuji-api contract::repo::git_dir_of_a_missing_folder_is_no_folder

## GitRepo::common_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir

## GitRepo::hooks_path_setting

- Return None when no hooks path is configured — wuji-api contract::repo::hooks_path_setting_unset_is_none

## GitRepo::config_setting

- Return None for any key — wuji-api contract::repo::config_setting_unset_is_none

## GitRefs::read_ref

- Return the object ID of a full ref name — wuji-api contract::refs::read_ref_gives_the_value
- Return None for an absent ref — wuji-api contract::refs::read_ref_absent_is_none
- Refuse a short name before running Git — wuji-api contract::refs::read_ref_refuses_a_short_name

## GitRefs::list_refs

- Return names and IDs under the requested prefix only — wuji-api contract::refs::list_refs_under_a_prefix
- Return an empty list when no ref matches — wuji-api contract::refs::list_refs_none_is_empty

## GitRefs::rev_parse

- Resolve a known revision to its commit — wuji-api contract::refs::rev_parse_names_a_commit
- Return None for an unknown revision — wuji-api contract::refs::rev_parse_unknown_is_none
- Return None for a blob ID — src/impl_git_refs_tests.rs::rev_parse
- Return None for a tree ID — src/impl_git_refs_tests.rs::rev_parse
- Resolve a commit ID to itself — src/impl_git_refs_tests.rs::rev_parse
- Return None for a full ref pointing to a blob — src/impl_git_refs_tests.rs::rev_parse
- Resolve HEAD to its commit — src/impl_git_refs_tests.rs::rev_parse
- Return None for HEAD when HEAD is all-zero — src/impl_git_refs_tests.rs::rev_parse
- Return None for an unknown full ref, 40-hex ID or 64-hex ID — src/impl_git_refs_tests.rs::rev_parse
- Refuse any revision other than HEAD, a valid full ref or a full 40- or 64-hex lowercase ID — src/impl_git_refs_tests.rs::rev_parse

## GitRefs::check_ref_format

- Accept a valid full ref name — wuji-api contract::refs::check_ref_format_valid_is_true
- Return false for an invalid name — wuji-api contract::refs::check_ref_format_invalid_is_false

## GitRefs::update_refs

- Move all refs when the expected values match — wuji-api contract::refs::update_refs_moves_every_ref
- Report a stale ref and leave every ref unchanged — wuji-api contract::refs::update_refs_stale_moves_nothing
- Delete a ref with a zero new ID — wuji-api contract::refs::update_refs_deletes_a_ref
- Refuse a deletion without an expected old ID before moving any ref — src/store_apply_refs_tests.rs::apply_refs
- Create an absent ref with an all-zero expected old ID — src/store_apply_refs_tests.rs::apply_refs
- Report code 128 and the missing new object ID without moving any ref — src/store_apply_refs_tests.rs::apply_refs

## GitRefs::update_refs_labelled

- Move refs with a label just as without one — wuji-api contract::refs::update_refs_labelled_moves_as_update_refs
- Create a ref beside a same-id guard when the guard matches — wuji-api contract::refs::update_refs_labelled_same_id_guard_commits_both
- Leave both refs unchanged when the same-id guard is stale — wuji-api contract::refs::update_refs_labelled_same_id_guard_stale_moves_nothing
- Refuse a same-id guard whose ref was deleted after the read, creating nothing and leaving it absent — wuji-api contract::refs::update_refs_labelled_same_id_guard_deleted_moves_nothing
- Answer Updated without moving or creating refs when there are no updates — wuji-api contract::refs::update_refs_labelled_no_updates_moves_nothing

## GitObjects::write_blob

- Preserve binary data including NUL and the final newline — wuji-api contract::objects::write_blob_reads_back_exactly
- Store and retrieve an empty blob — wuji-api contract::objects::write_blob_empty_reads_back_empty

## GitObjects::object_bytes

- Preserve binary data including NUL and the final newline — wuji-api contract::objects::write_blob_reads_back_exactly
- Store and retrieve an empty blob — wuji-api contract::objects::write_blob_empty_reads_back_empty
- Return objects in request order including repeated IDs — wuji-api contract::objects::object_bytes_keeps_order_and_repeats
- Return an empty list for no IDs — wuji-api contract::objects::object_bytes_none_is_empty
- Report an absent object as an error — wuji-api contract::objects::object_bytes_absent_is_an_error

## GitObjects::tree_of_files

- Read back the supplied blob at its path — wuji-api contract::objects::tree_of_files_reads_back_through_tree_entry
- Build the empty tree from no files — wuji-api contract::objects::tree_of_files_none_is_the_empty_tree
- Refuse an invalid file path — wuji-api contract::objects::tree_of_files_refuses_a_bad_path

## GitObjects::tree_entry

- Read back the supplied blob at its path — wuji-api contract::objects::tree_of_files_reads_back_through_tree_entry
- Return the blob ID for a file — wuji-api contract::objects::tree_entry_gives_a_files_blob
- Return None for an absent path — wuji-api contract::objects::tree_entry_absent_is_none
- Refuse a folder as a blob — wuji-api contract::objects::tree_entry_refuses_a_folder

## GitObjects::commit_info

- Preserve tree, parents, author with raw date and message on a commit round trip — wuji-api contract::objects::commit_info_reads_back_commit_tree

## GitObjects::commit_tree

- Refuse a message holding NUL with “message contains NUL” and no exit code before reading the tree — wuji-api contract::objects::commit_tree_refuses_a_nul_message
- Preserve tree, parents, author with raw date and message on a commit round trip — wuji-api contract::objects::commit_info_reads_back_commit_tree

## GitObjects::tree_of

- Peel a commit to its tree — wuji-api contract::objects::tree_of_a_commit_is_its_tree
- Return a tree ID unchanged — wuji-api contract::objects::tree_of_a_tree_is_itself
- Refuse a blob as a tree — wuji-api contract::objects::tree_of_a_blob_is_an_error

## GitObjects::tree_entry_kind

- Distinguish a file, a folder and an absent path — wuji-api contract::objects::tree_entry_kind_answers_file_folder_and_absent

## GitObjects::tree_entry_typed

- Return NotABlob for a folder — wuji-api contract::objects::tree_entry_typed_folder_is_not_a_blob
- Return NotABlob with kind Commit for a nested repository entry — wuji-api contract::objects::tree_entry_typed_gitlink_is_not_a_blob
- Return None for a path under a file — wuji-api contract::objects::tree_entry_typed_under_a_file_is_none

## GitObjects::tree_with_blobs

- Replace the selected file contents — wuji-api contract::objects::tree_with_blobs_replaces_contents
- Refuse a path absent from the base, with the GitError '<path>: absent from the base tree' — wuji-api contract::objects::tree_with_blobs_refuses_a_path_the_base_lacks
- Return the base tree for no replacements — wuji-api contract::objects::tree_with_blobs_no_paths_is_the_base_tree
- Keep executable and link entries — wuji-api contract::objects::tree_builders_keep_executable_and_link_entries
- Keep the kind of every entry, including a replaced file or executable file — src/store_tree_with_blobs_tests.rs::tree_with_blobs
- Refuse a link, nested repository or folder with “<path>: the base tree holds a <kind>, not a file” — src/store_tree_with_blobs_tests.rs::tree_with_blobs
- Refuse a repeated path with “<path>: given more than once”, checking the whole list before any per-path refusal — src/store_tree_with_blobs_tests.rs::tree_with_blobs
- Refuse a path absent from the base with “<path>: absent from the base tree” — src/store_tree_with_blobs_tests.rs::tree_with_blobs
- Refuse a repeated path over the whole list before any per-path refusal, and a folder with “dir: the base tree holds a Folder, not a file” — wuji-api contract::objects::tree_with_blobs_refuses_repeats_first_then_each_kind

## GitObjects::tree_with_paths_answered

- Replace selected entries, remove selected paths missing at source and keep the rest — wuji-api contract::objects::tree_with_paths_answered_takes_paths_from_from
- Refuse overlapping paths — wuji-api contract::objects::tree_with_paths_answered_refuses_overlapping_paths
- Keep executable and link entries — wuji-api contract::objects::tree_builders_keep_executable_and_link_entries
- Give an answered path the kind the source tree holds and keep the base's kind elsewhere — src/store_tree_with_paths_answered_tests.rs::tree_with_paths_answered
- Answer Unreadable with the set message, once, after unreadable_answer — src/git_memory_unreadable_answer_tests.rs::unreadable_answer

## GitObjects::trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## GitObjects::with_trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## GitRepo::repo

- Return the initial repository folder — wuji-api contract::repo::toplevel_is_the_repository_folder

## GitRepo::at

- Return a handle for the requested folder without changing the original folder — src/impl_git_repo_tests.rs::at
- Share objects and refs across folders — src/impl_git_repo_tests.rs::at
- Share injected failures across folders — src/git_memory_fail_once_tests.rs::fail_once

## GitRepo::hooks_path

- Return top/.git/hooks from either folder — src/impl_git_repo_tests.rs::hooks_path

## GitRepo::version

- Return Version::FLOOR until a version is set — src/impl_git_repo_tests.rs::version
- Return the version set by GitMemory::set_version — src/git_memory_set_version_tests.rs::set_version

## GitRepo::output_chars

- Refuse to count git output characters — src/impl_git_repo_tests.rs::output_chars

## GitHistory::is_ancestor

- Accept an ancestor — src/impl_git_history_tests.rs::is_ancestor
- Accept the same commit — src/impl_git_history_tests.rs::is_ancestor
- Reject a descendant as an ancestor — src/impl_git_history_tests.rs::is_ancestor
- Return an error for an unknown ID — src/impl_git_history_tests.rs::is_ancestor

## GitHistory::merge_base

- Return the shared ancestor of two branches — wuji-api contract::history::merge_base_of_two_branches
- Return None for unrelated histories — wuji-api contract::history::merge_base_of_unrelated_is_none

## GitHistory::rev_list

- Return commits in the range oldest first — wuji-api contract::history::rev_list_is_oldest_first

## GitHistory::first_parent_list

- List commits oldest first — src/impl_git_history_tests.rs::first_parent_list
- Exclude the second parent of a merge — src/impl_git_history_tests.rs::first_parent_list
- Return an empty list for identical base and tip — src/impl_git_history_tests.rs::first_parent_list

## GitHistory::changed_files

- Name the paths that differ between the trees — wuji-api contract::history::changed_files_names_differing_paths
- Name a path whose mode alone changed, including a file made a link — wuji-api contract::history::changed_files_names_a_mode_only_change
- Name a path made executable or made a link with the same blob, and leave one with the same kind and blob out — src/impl_git_history_tests.rs::changed_files

## GitHistory::patch_id

- Assign the same ID to the same change on different bases — wuji-api contract::history::patch_id_same_change_same_id_on_any_base
- Return None for an empty change — wuji-api contract::history::patch_id_empty_change_is_none
- Ignore line numbers and differences beyond three lines of context — src/impl_git_history_tests.rs::patch_id
- Give different context within three lines a different ID — src/impl_git_history_tests.rs::patch_id
- Ignore whitespace in changed lines — src/impl_git_history_tests.rs::patch_id
- Give a different line change a different ID — src/impl_git_history_tests.rs::patch_id
- Keep the pinned ids for swapped, repeated and mixed delete-insert changes — src/impl_git_history_tests.rs::patch_id_pinned
- Give a mode-only commit an id, different from the reverse mode change — wuji-api contract::history::patch_id_of_a_mode_only_commit_is_some

## patch_lines

- Tag removed, added and unchanged lines with up to three lines of context on each side — src/patch_lines_tests.rs::patch_lines
- Join changes separated by at most six unchanged lines without repeating context — src/patch_lines_tests.rs::patch_lines
- Split changes separated by more than six unchanged lines into separate hunks — src/patch_lines_tests.rs::patch_lines
- Add every line of a new file — src/patch_lines_tests.rs::patch_lines
- Remove every line of a deleted file — src/patch_lines_tests.rs::patch_lines
- Return no changes for equal inputs — src/patch_lines_tests.rs::patch_lines
- Preserve binary bytes and newline endings around unchanged lines — src/patch_lines_tests.rs::patch_lines

## GitHistory::range_diff_ranges

- Refuse to produce range-diff output — src/impl_git_history_tests.rs::range_diff_ranges

## GitHistory::merge_tree

- Combine changes to different paths cleanly — wuji-api contract::history::merge_tree_different_paths_is_clean
- Accept identical changes on both sides without conflict — wuji-api contract::history::merge_tree_same_change_both_sides_is_clean
- Report the path changed differently on both sides as conflicted — wuji-api contract::history::merge_tree_different_changes_one_path_is_conflicted
- Merge a mode-only change on one side, the other side unchanged, cleanly, keeping the executable entry — wuji-api contract::history::merge_tree_mode_only_change_is_clean_and_keeps_executable

## GitHistory::replay

- Return the proposed move onto the new base without moving the ref — wuji-api contract::history::replay_onto_a_new_base
- Report a conflict without moving the ref — wuji-api contract::history::replay_conflicting_is_conflicted
- Refuse a merge commit in the range with code 128 and git's text, without moving the ref — wuji-api contract::history::replay_refuses_a_merge_commit
- Drop a single-parent or root commit the replay empties, keep one empty at its source, and answer onto when every commit is dropped — src/impl_git_history_replay_tests.rs::replay

## GitHistory::replay_available

- Answer true where replay runs — wuji-api contract::history::replay_onto_a_new_base
- Answer false after replay_unavailable — src/impl_git_history_tests.rs::replay_available; real gitio's false: crates/gitio/tests/typed/replay_available.rs

## GitObjects::disk_usage_only

- Return zero for no refs — src/store_disk_usage_only_tests.rs::disk_usage_only
- Sum the stored byte lengths of exclusive commits, trees and blobs once each — src/store_disk_usage_only_tests.rs::disk_usage_only
- Exclude objects reachable from any unselected ref — src/store_disk_usage_only_tests.rs::disk_usage_only
- Exclude objects reachable from the top folder's HEAD — src/store_disk_usage_only_tests.rs::disk_usage_only
- Exclude ancestors of a linked folder's detached HEAD — src/store_disk_usage_only_tests.rs::disk_usage_only
- Name a missing ref with exit code 128 — src/store_disk_usage_only_tests.rs::disk_usage_only
- Refuse non-full names without an exit code — src/store_disk_usage_only_tests.rs::disk_usage_only
- Refuse non-plain names without an exit code — src/store_disk_usage_only_tests.rs::disk_usage_only
- Validate all names before looking up any ref — src/store_disk_usage_only_tests.rs::disk_usage_only

## TestFiles (the file_system contract's test owner)

- Clone every build dir, so the clone case expects Shared or Copied — wuji-api contract::file_system::clone_tree_target_holds_the_source_files
- Refuse a build dir whose source folder is unreadable, or keep one already in the target; answer Absent and copy nothing when a folder above the source is unreadable, and when the only link among the build dir's ancestors lies beneath an unreadable folder; refuse a clone into a target whose folder root, holder or an ancestor of the holder is unreadable, naming it as the real owner does, and never answer Kept for a target inside an unreadable holder — src/test_files/copy_tree_tests.rs::copy_tree
- When folders at two levels above the target are unreadable, name the outermost, as the real owner does — src/test_files/copy_tree_tests.rs::copy_tree
- Refuse a clone into a target whose folder root, holder or holder ancestor is unreadable with the real owner's text, never Kept when the target is already there — wuji-api contract::file_system::clone_tree_into_a_marked_destination_is_refused_never_kept
- Set a file's time, through a link to its target, and never let a later write stamp older, and panic when the path does not resolve: beneath an unreadable folder, through a file, or through a link loop — src/test_files/set_mtime_tests.rs::set_mtime
- Stamp a link when it is made — src/test_files/make_link_tests.rs::make_link
- Count a link's own time toward newest — src/test_files/tree_size_tests.rs::tree_size
- Count a folder's time toward newest with no bytes, leaving out the root and skipped folders — src/test_files/tree_size_tests.rs::tree_size
- Refuse measure_tree with PermissionDenied naming an unreadable folder at or below the path, not one under a skipped name, and naming the path itself when it lies beneath an unreadable folder — src/test_files/tree_size_tests.rs::tree_size_with_unreadable_folder
- Mark a folder unreadable, through a link its target, and mark nothing for a file or a missing path, and panic when the path does not resolve: beneath an unreadable folder, through a file, or through a link loop — src/test_files/set_unreadable_tests.rs::set_unreadable

## TestFiles::write_whole_executable

- Write a file that runnable then answers true for — wuji-api contract::file_system::executable_file_is_runnable

## TestFiles::write_link

- Make a link at the path naming the target, making missing parents; entry reports the link without following it — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there
- Replace a file or a link already at the path — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there
- Refuse a folder at the path with IsADirectory, leaving the folder and what it holds — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [over a folder]
- On Windows, turn each / of the target into \ through wuji-types' link_target_path — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [missing parent]
- On Windows, refuse a non-UTF-8 target with InvalidData, leaving the path as it was — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [non-UTF-8 target]

## TestFiles::runnable

- Answer true for a file written executable — wuji-api contract::file_system::executable_file_is_runnable
- Answer false for a missing path, a folder and a broken link — wuji-api contract::file_system::missing_folder_and_broken_link_are_not_runnable
- Answer false for an ordinary file on unix and true elsewhere — wuji-api contract::file_system::ordinary_file_runnable_depends_on_platform
- Follow a link to a file written executable and answer true — src/test_files/runnable_tests.rs::runnable
- Answer false for a link loop on every platform — src/test_files/runnable_tests.rs::runnable

## TestFiles::write_whole

- Clear the executable mark of the file it overwrites, so runnable is false on unix — src/test_files/runnable_tests.rs::runnable

## TestFiles::append_line

- Keep the executable mark of the file it appends to — src/test_files/runnable_tests.rs::runnable
- Make a new file without the executable mark, so runnable is false on unix — src/test_files/runnable_tests.rs::runnable

## TestFiles::rename

- Carry the executable marks of a folder's files to the new folder — src/test_files/runnable_tests.rs::runnable
- Move a folder's marks, files, links and times to the destination and leave none at the source — src/test_files/move_entry_tests.rs::move_entry
- Carry a file's mark to its new path and drop it at the old one — src/test_files/move_entry_tests.rs::move_entry
- Drop the destination's mark when a link moves over a marked file — src/test_files/move_entry_tests.rs::move_entry
- Refuse a missing source or destination parent with NotFound, a move into itself with InvalidInput, a folder onto a non-empty folder with DirectoryNotEmpty, a file or link onto a folder with IsADirectory, and a folder onto a file or link with NotADirectory — src/test_files/move_entry_tests.rs::move_entry
- Succeed when source and destination are the same — src/test_files/move_entry_tests.rs::move_entry
- Move a folder's unreadable marks to the destination, leaving none at the source — src/test_files/move_entry_tests.rs::move_entry
- Refuse a move into or out of an unreadable folder, an unreadable folder's move to another parent, and a folder's move over an unreadable empty folder, with PermissionDenied, leaving both in place and the destination still unreadable — src/test_files/move_entry_tests.rs::move_entry

## TestFiles::remove_file

- Drop the file's executable mark, so a file appended later at that path is not runnable on unix — src/test_files/runnable_tests.rs::runnable

## TestFiles::remove_tree

- Drop the executable marks under the folder, so a file appended later there is not runnable on unix — src/test_files/runnable_tests.rs::runnable
- Refuse a folder with an unreadable mark at or under it with PermissionDenied and leave every entry and mark in place, an entry beneath the mark answering PermissionDenied and the folder still answering Folder; the real owner refuses too and keeps the marked folder, but may first remove entries it read before it — src/test_files/impl_file_system_tests.rs::remove_tree
- Refuse and keep the marked folder listed, as the real owner does — wuji-api contract::file_system::remove_tree_of_an_unreadable_folder_keeps_it

## TestFiles::list

- Refuse an unreadable folder and any path beneath it with PermissionDenied — src/test_files/list_tests.rs::list
- List an ordinary folder's names in order, answer None for a missing folder and refuse a file with NotADirectory — src/test_files/list_tests.rs::list

## TestFiles::create_dir_all

- Resolve the path through links first, refusing a path beneath an unreadable folder, directly or through a link, with PermissionDenied, making nothing, and succeed on the unreadable folder itself — src/test_files/create_dir_all_tests.rs::create_dir_all
- Make every missing folder on an ordinary path, and at a link's target rather than at the link — src/test_files/create_dir_all_tests.rs::create_dir_all
- Refuse a new folder made through a link into an unreadable folder with PermissionDenied, leaving the link — wuji-api contract::file_system::create_dir_all_through_a_link_into_an_unreadable_folder_is_refused

## TestFiles::write_new

- Create a file exclusively, preserving the first bytes on a repeat — wuji-api contract::file_system::write_new_creates_once_and_keeps_the_first_bytes
- Ignore mode, refuse a file, folder or dangling link with AlreadyExists and a missing parent with NotFound — src/test_files/write_new_tests.rs::write_new

## TestFiles::write_whole_synced

- Make missing parents and replace all bytes as write_whole does — wuji-api contract::file_system::write_whole_synced_replaces_the_whole_file
- Clear an executable mark and allow an empty replacement — src/test_files/write_whole_synced_tests.rs::write_whole_synced

## TestFiles::create_dir

- Create one folder level, refusing a missing parent with NotFound and a second creation with AlreadyExists — wuji-api contract::file_system::create_dir_makes_one_new_level
- Refuse a file or dangling link with AlreadyExists — src/test_files/create_dir_tests.rs::create_dir

## Guards::beneath_unreadable

- Answer true for a path at any depth beneath an unreadable folder, and false for the folder itself, a sibling and a path whose name only starts with the folder's name — src/test_files/beneath_unreadable_tests.rs::beneath_unreadable

## Guards::resolve

- Refuse a path through an unreadable folder with PermissionDenied, directly or by a followed link, and resolve the unreadable folder itself — src/test_files/resolve_tests.rs::resolve

## Guards::new_path

- Resolve links in the parent, not the final name, and require the resolved parent to exist — src/test_files/new_path_tests.rs::new_path
- Refuse a path under an unreadable folder with PermissionDenied, through Guards::resolve, before checking whether it exists, so create_dir and write_new refuse it — src/test_files/new_path_tests.rs::new_path

## TestFiles::remove_dir

- Remove only an empty folder, keeping a non-empty folder and its contents — wuji-api contract::file_system::remove_dir_removes_only_an_empty_folder
- Refuse a file or link with NotADirectory, a non-empty folder with DirectoryNotEmpty and a missing folder with NotFound — src/test_files/remove_dir_tests.rs::remove_dir
- Drop the folder's unreadable mark, so a folder made again there measures — src/test_files/remove_dir_tests.rs::remove_dir

## TestFiles::canonicalize

- Resolve a link and refuse a missing tail with NotFound — wuji-api contract::file_system::canonicalize_resolves_a_link_and_refuses_a_missing_part
- Resolve links before .. and answer NotFound for a missing part before .. or an empty path — src/test_files/canonicalize_tests.rs::canonicalize

## Guards::canonical

- Refuse a path beneath an unreadable folder with PermissionDenied, directly or through a followed link, and canonicalize the unreadable folder itself — src/test_files/canonical_tests.rs::canonical
- Leave a link unresolved in realpath_forgiving when its target lies beneath an unreadable folder — src/test_files/canonical_tests.rs::canonical
