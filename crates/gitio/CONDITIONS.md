# gitio conditions

## Git::at

- Use the supplied folder for the new handle and its toplevel query — tests/typed/at.rs::at

## Git::changed_files

- Name the paths that differ between the trees — wuji-api contract::history::changed_files_names_differing_paths
- Name both paths of a file moved with identical content — wuji-api contract::history::changed_files_names_differing_paths
- Preserve spaces and newlines in changed path names as git lists them — tests/typed/changed_files_space_and_newline_names.rs::changed_files_space_and_newline_names
- Pass through Git's code 128 and stderr naming a missing commit on either side — tests/typed/changed_files_missing_commit_is_128.rs::changed_files_missing_commit_is_128
- Name a path whose mode alone changed, including a file made a link — wuji-api contract::history::changed_files_names_a_mode_only_change

## Git::check_ref_format

- Accept a valid full ref name — wuji-api contract::refs::check_ref_format_valid_is_true
- Return false for an invalid name — wuji-api contract::refs::check_ref_format_invalid_is_false

## Git::commit_info

- Preserve tree, parents, author with raw date and message on a commit round trip — wuji-api contract::objects::commit_info_reads_back_commit_tree
- Reject an unreadable commit message even when its tree can be peeled — tests/typed/tree_of.rs::tree_of_peels_to_the_tree

## Git::commit_tree

- Preserve tree, parents, author with raw date and message on a commit round trip — wuji-api contract::objects::commit_info_reads_back_commit_tree
- Verify commits signed with the configured SSH key — tests/typed/signed_commits.rs::commit_tree_signing
- Leave commits unsigned when signing is unset — tests/typed/signed_commits.rs::commit_tree_signing
- Report signing failure for a missing key — tests/typed/signed_commits.rs::commit_tree_signing

## Git::commit_with_hooks

- With no hooks return the commit and unchanged message — wuji-api contract::folder::commit_with_hooks_with_no_hooks_commits
- Report refusing hook, output and status — tests/typed/commit_with_hooks_refusal.rs::commit_with_hooks_refusal
- Skip commit-msg after pre-commit refuses — tests/typed/commit_with_hooks_refusal.rs::commit_with_hooks_refusal
- Leave HEAD and refs unchanged on refusal — tests/typed/commit_with_hooks_refusal.rs::commit_with_hooks_refusal
- Verify commits signed with the configured SSH key — tests/typed/signed_commits.rs::commit_with_hooks_signing
- Leave commits unsigned when signing is unset — tests/typed/signed_commits.rs::commit_with_hooks_signing
- Report signing failure for a missing key — tests/typed/signed_commits.rs::commit_with_hooks_signing
- Peel tree-ish inputs before invoking hooks — tests/typed/tree_ish_writes.rs::tree_ish_writes_commit_with_hooks

## Git::common_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir
- Return the same canonical shared store from main and linked worktrees — tests/typed/worktrees.rs::common_dir_from_a_linked_worktree_and_the_main_one_is_the_canonical_shared_store

## GitObjects::disk_usage_only

- Return zero for no refs without running Git — src/git_impl_git_objects_tests.rs::disk_usage_only_of_no_refs_is_zero_without_running_git
- Count objects reachable only from one selected ref — tests/typed/disk_usage_only.rs::disk_usage_only
- Exclude objects shared with another ref, and count them when both refs are selected — tests/typed/disk_usage_only.rs::disk_usage_only
- Count zero for a checked-out ref — tests/typed/disk_usage_only.rs::disk_usage_only
- Report an unknown ref with Git's code and its name — tests/typed/disk_usage_only.rs::disk_usage_only
- Refuse a ref without the refs/ prefix without a code — tests/typed/disk_usage_only.rs::disk_usage_only

## Git::fetch_ref

- Copy the source ref and its objects — wuji-api contract::remote::fetch_ref_copies_a_ref
- Report MissingSource for a missing remote ref — wuji-api contract::remote::fetch_ref_missing_source
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- Report MissingSource for a missing remote ref when Git prints a warning line before the fatal line — tests/typed/fetch_ref_warning.rs::fetch_ref_warning

## Git::first_parent_list

- List commits after the base oldest first — tests/typed/first_parent_list.rs::first_parent_list
- Leave out a merge’s other parent — tests/typed/first_parent_list.rs::first_parent_list
- Return no commits when base equals tip — tests/typed/first_parent_list.rs::first_parent_list
- Report code 128 for an unknown commit — tests/typed/first_parent_list.rs::first_parent_list

## Git::folder_move_with_receipts

- Move the index and files without moving HEAD — wuji-api contract::folder::folder_move_moves_index_and_files
- Refuse to overwrite a local edit and leave index and files unchanged — wuji-api contract::folder::folder_move_refuses_over_a_local_edit
- Take an identical untracked file — wuji-api contract::folder::folder_move_takes_identical_untracked
- Take an identical untracked file in executable mode — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Refuse mismatched mode — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Roll back index changes beside a blocker — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Keep unrelated staged changes — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Exclude paths already staged as the target from refusals — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Resume after the index step — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Overwrite an ignored file in the way at a target path and keep other ignored files — tests/typed/folder_move_ignored.rs::folder_move_replaces_an_ignored_obstruction
- Resolve candidates from a subfolder — tests/typed/folder_move_identical_untracked.rs::folder_move_identical_untracked
- Overwrite matched receipts only — wuji-api contract::folder::folder_move_takes_receipts
- Keep unmatched blockers and restore the index on refusal — tests/typed/folder_move_receipts.rs::folder_move_receipts
- Refuse to move over an unmerged index with code 128 — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Protect both files with an empty predicate — tests/typed/folder_move_receipts.rs::folder_move_receipts
- Leave a deleted receipt outside the sparse selection absent — tests/typed/folder_move_receipts.rs::folder_move_receipts
- Refuse removal of an unmatched untracked file — tests/typed/folder_move_receipts.rs::folder_move_removed_receipts
- Delete a matched receipt removed by the target even when its bytes equal the old version — tests/typed/folder_move_receipts.rs::folder_move_removed_receipts
- Peel annotated tags and commits with non-UTF-8 messages on either side — tests/typed/tree_ish_writes.rs::tree_ish_writes_accept_commits_and_trees
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a mode-only move, leaving the file runnable and held by the index, and refuse an untracked file with the same bytes and another mode (unix) — wuji-api contract::folder::folder_move_writes_a_mode_only_change
- Replace a tracked file with a symbolic link naming its target when the new tree holds a link there (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## Git::git_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir
- A linked worktree's absolute Git directory is its own admin dir under the shared store's worktrees, the same one worktree_list gives — wuji-api contract::folder::git_dir_of_a_linked_worktree_is_its_admin_dir
- Refuse an existing folder outside every repository with code 128 and a missing folder with no code, each naming the folder — tests/typed/folder_named_in_error.rs::folder_named_in_error
- A missing folder is refused with the no-folder refusal naming it (`is_no_folder()`) — wuji-api contract::repo::git_dir_of_a_missing_folder_is_no_folder

## Git::head

- Return the checked-out branch ref and commit — wuji-api contract::folder::head_names_the_branch_and_commit

## Git::hooks_path

- Default to hooks under the common directory — tests/typed/hooks_path.rs::hooks_path
- Resolve relative core.hooksPath from the worktree top — tests/typed/hooks_path.rs::hooks_path

## Git::config_setting

- Return None for an unset key — wuji-api contract::repo::config_setting_unset_is_none
- Report the value, Local scope and absolute origin for set and empty user.name and user.email — tests/typed/config_setting.rs::config_setting

## Git::hooks_path_setting

- Return None when no hooks path is configured — wuji-api contract::repo::hooks_path_setting_unset_is_none
- Distinguish empty from unset — tests/typed/hooks_path_setting.rs::hooks_path_setting
- Report the origin and scope of system, global, local and worktree settings — tests/typed/hooks_path_setting.rs::hooks_path_setting

## Git::index_tree

- Return the staged tree even when the working file differs — wuji-api contract::folder::set_index_leaves_the_files
- Return the unchanged index after an empty path list — wuji-api contract::folder::write_blob_paths_no_paths_writes_nothing
- Return the replacement tree after writing over a local edit — wuji-api contract::folder::write_blob_paths_writes_over_a_local_edit
- Return the new tree after a successful folder move — wuji-api contract::folder::folder_move_moves_index_and_files
- Return the old tree after a folder move is refused — wuji-api contract::folder::folder_move_refuses_over_a_local_edit
- Distinguish an index tree from ordered unmerged paths — src/index_tree_from_outcome_tests.rs::converts_index_tree_outcomes
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse an unmerged index as Unmerged naming the path — wuji-api contract::folder::conflicted_index_is_reported_and_refused

## Git::is_ancestor

- Recognize an ancestor through a second parent — tests/typed/is_ancestor.rs::is_ancestor
- Count a commit as its own ancestor — tests/typed/is_ancestor.rs::is_ancestor
- Return false for an unreachable commit — tests/typed/is_ancestor.rs::is_ancestor
- Report code 128 for an unknown commit — tests/typed/is_ancestor.rs::is_ancestor

## Git::is_sparse

- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Report a cone covering every tracked path as not sparse — wuji-api contract::folder::is_sparse_false_when_the_cone_covers_every_path

## Git::list_refs

- Return names and IDs under the requested prefix only — wuji-api contract::refs::list_refs_under_a_prefix
- Return an empty list when no ref matches — wuji-api contract::refs::list_refs_none_is_empty
- Do not add a folder argument for the handle’s own repository — tests/typed/folder_named_in_error.rs::folder_named_in_error

## Git::ls_remote

- List the remote ref names and object IDs without a pattern — tests/typed/ls_remote.rs::ls_remote
- Match a tail of whole path parts — tests/typed/ls_remote.rs::ls_remote
- Return no refs for an unmatched pattern — tests/typed/ls_remote.rs::ls_remote
- Report code 128, read as unreachable, for an unknown remote name, a missing path and a refused connection — tests/typed/ls_remote.rs::ls_remote
- List every ref under a glob at any depth, not a sibling sharing its prefix, only the named ref for an exact pattern, and a ref by its tail at a whole path boundary — wuji-api contract::remote::ls_remote_glob_lists_the_refs_under_it
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable

## Git::maintenance

- Complete maintenance without changing a ref — wuji-api contract::folder::maintenance_succeeds

## Git::merge_base

- Return the shared ancestor of two branches — wuji-api contract::history::merge_base_of_two_branches
- Return None for unrelated histories — wuji-api contract::history::merge_base_of_unrelated_is_none

## Git::merge_tree

- Combine changes to different paths cleanly — wuji-api contract::history::merge_tree_different_paths_is_clean
- Accept identical changes on both sides without conflict — wuji-api contract::history::merge_tree_same_change_both_sides_is_clean
- Report the path changed differently on both sides as conflicted — wuji-api contract::history::merge_tree_different_changes_one_path_is_conflicted
- Retain conflict markers and both sides in a conflicted tree's blob — tests/typed/merge_tree_conflict_markers.rs::merge_tree_conflict_markers
- Read common info/attributes in a linked worktree and use its union driver — tests/typed/linked_worktree_reads_common_info_attributes.rs::linked_worktree_reads_common_info_attributes
- Merge changes to different lines of one file cleanly — tests/typed/merge_tree_line_merge_different_lines.rs::merge_tree_line_merge_different_lines
- Report a path both sides changed to different gitlinks as conflicted — tests/typed/merge_tree_conflicted_gitlink.rs::merge_tree_conflicted_gitlink
- Merge a mode-only change on one side, the other side unchanged, cleanly, keeping the executable entry — wuji-api contract::history::merge_tree_mode_only_change_is_clean_and_keeps_executable

## Git::nested_pins

- Return an empty list when the index has no nested repositories — wuji-api contract::folder::nested_pins_none_is_empty
- Answer a linked folder's index pin there and none at the top — wuji-api contract::folder::nested_pins_answers_a_pinned_folder
- Read index pins from a subfolder without rewriting the index — tests/typed/nested_pins.rs::nested_pins_lists_index_pins_from_any_folder_without_writing
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## Git::new

- Retain the supplied repository path — src/git_new_tests.rs::new_keeps_repo
- Accept an owned path — src/git_new_tests.rs::new_takes_a_pathbuf

## Git::object_bytes

- Preserve binary data including NUL and the final newline — wuji-api contract::objects::write_blob_reads_back_exactly
- Store and retrieve an empty blob — wuji-api contract::objects::write_blob_empty_reads_back_empty
- Return objects in request order including repeated IDs — wuji-api contract::objects::object_bytes_keeps_order_and_repeats
- Return an empty list for no IDs — wuji-api contract::objects::object_bytes_none_is_empty
- Report an absent object as an error — wuji-api contract::objects::object_bytes_absent_is_an_error
- Return non-UTF-8 bytes unchanged — tests/typed/object_bytes.rs::object_bytes_returns_stored_bytes
- Report the absent object ID from git's batch output — tests/typed/object_bytes_absent.rs::object_bytes_absent

## Git::output_chars

- Convert baseline queries and reject invalid ranges and filters — src/listing_from_query_tests.rs::converts_baseline_queries
- Count characters, not UTF-8 bytes, in a nonempty diff — tests/typed/output_chars.rs::output_chars
- Return zero for an empty diff — tests/typed/output_chars.rs::output_chars
- Refuse an unknown revision without an exit code — tests/typed/output_chars.rs::output_chars
- Preserve Git's nonzero exit code — tests/typed/output_chars.rs::output_chars

## Git::patch_id

- Assign the same ID to the same change on different bases — wuji-api contract::history::patch_id_same_change_same_id_on_any_base
- Return None for an empty change — wuji-api contract::history::patch_id_empty_change_is_none
- Give a mode-only commit an id, different from the reverse mode change — wuji-api contract::history::patch_id_of_a_mode_only_commit_is_some

## Git::path_kind

- Distinguish files, folders and nested repositories — src/path_kind_from_entry_kind_tests.rs::converts_entry_kind_to_path_kind
- Treat regular files, executable files and links as files — tests/typed/path_kind.rs::path_kind
- Return folder and gitlink kinds — tests/typed/path_kind.rs::path_kind
- Return None for absent paths and spellings Git does not store — tests/typed/path_kind.rs::path_kind
- Refuse an empty path or a path ending in slash — tests/typed/path_kind.rs::path_kind

## Git::push_labelled

- Create the remote ref with its objects — wuji-api contract::remote::push_labelled_sets_a_ref
- Report UpToDate for an unchanged ref — wuji-api contract::remote::push_labelled_up_to_date
- Refuse a stale lease and keep the remote ref — wuji-api contract::remote::push_labelled_stale_lease_is_refused
- Leave all remote refs unchanged on one atomic refusal — wuji-api contract::remote::push_labelled_atomic_one_refused_refuses_all
- Create a remote ref beside a matching same-id guard in an atomic push — wuji-api contract::remote::push_labelled_atomic_same_id_guard_pushes_both
- Refuse both requests and leave the remote unchanged when the same-id guard is stale — wuji-api contract::remote::push_labelled_atomic_same_id_guard_stale_refuses_all
- Move no refs/remotes/* ref, on a remote added by name with git's default fetch refspec, when a ref is refused by a stale lease or as non-fast-forward, or when an atomic push with one ref refused lands none — wuji-api contract::remote::push_labelled_refused_moves_no_tracking_ref
- Pass the operation label to local and remote hooks — tests/land_ops/push.rs::push_labelled_passes_the_label_to_local_and_remote_hooks
- Report each ref outcome for a multi-ref atomic push with valid or stale leases — tests/land_ops/push.rs::atomic_push_labelled_moves_every_ref_or_none
- Fail without moving any ref when the remote lacks atomic support — tests/land_ops/push.rs::atomic_push_labelled_to_a_remote_without_atomic_is_an_error_and_moves_nothing
- Answer an error read as unreachable for a push to a missing path — tests/typed/push_unreachable.rs::push_labelled_to_a_missing_path_is_unreachable
- Answer an error read as a pre-push refusal when a local pre-push hook exits 1 — tests/typed/push_unreachable.rs::push_labelled_with_a_refusing_pre_push_hook_is_a_pre_push_refusal
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable

## Git::put_on_branch

- Pass the label to the reference-transaction hook — tests/typed/op_label.rs::put_on_branch_passes_the_label_to_the_reference_transaction_hook
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## Git::range_diff_ranges

- Mark identical one-commit series equal in the returned text — tests/typed/range_diff_ranges.rs::range_diff_ranges

## Git::read_ref

- Return the object ID of a full ref name — wuji-api contract::refs::read_ref_gives_the_value
- Return None for an absent ref — wuji-api contract::refs::read_ref_absent_is_none
- Refuse a short name before running Git — wuji-api contract::refs::read_ref_refuses_a_short_name

## Git::remote_push_urls

- Use the remote URL by default — tests/typed/remote_push_urls.rs::remote_push_urls
- Use pushurl instead of the remote URL when set — tests/typed/remote_push_urls.rs::remote_push_urls
- Report code 2 for an unknown remote — tests/typed/remote_push_urls.rs::remote_push_urls

## Git::replay

- Return the proposed move onto the new base without moving the ref — wuji-api contract::history::replay_onto_a_new_base
- Report a conflict without moving the ref — wuji-api contract::history::replay_conflicting_is_conflicted
- Refuse a merge commit in the range with code 128 and git's text, without moving the ref — wuji-api contract::history::replay_refuses_a_merge_commit
- Unite text with attributes from onto despite the folder's -merge — tests/typed/replay_union_driver_from_onto.rs::replay_union_driver_from_onto
- Report a conflict with attributes from the topic — tests/typed/replay_union_driver_from_onto.rs::replay_union_driver_from_onto

## Git::replay_available

- Return false when Git refuses replay help with exit 129 — tests/typed/replay_available.rs::conversion_replay_available_when_git_refuses_help
- Recognize replay support in the installed Git — tests/typed/replay_available.rs::conversion_replay_available_with_installed_git

## Git::repo

- Answer the folder the handle was made on — wuji-api contract::repo::toplevel_is_the_repository_folder

## Git::rev_list

- Return commits in the range oldest first — wuji-api contract::history::rev_list_is_oldest_first

## Git::rev_parse

- Resolve a known revision to its commit — wuji-api contract::refs::rev_parse_names_a_commit
- Return None for an unknown revision — wuji-api contract::refs::rev_parse_unknown_is_none
- Return None for a blob ID, tree ID or full ref pointing to a blob — tests/typed/rev_parse.rs::rev_parse
- Resolve HEAD and a commit ID to the commit — tests/typed/rev_parse.rs::rev_parse
- Peel an annotated tag to its commit — tests/typed/rev_parse.rs::rev_parse

## Git::set_index

- Replace the index without changing working files — wuji-api contract::folder::set_index_leaves_the_files
- Keep the supplied folder spelling on failure — tests/typed/folder_named_in_error.rs::folder_named_in_error
- Refuse a missing folder before starting Git — tests/typed/folder_named_in_error.rs::folder_named_in_error
- Accept tree, commit and annotated tag inputs — tests/typed/tree_ish_writes.rs::tree_ish_writes_accept_commits_and_trees
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## Git::snapshot_tree_excluding

- Omit new files under a folder of the excluded name at the top and at any depth, and take a file named like the folder — wuji-api contract::folder::snapshot_tree_excluding_leaves_out_an_excluded_folder
- Leave out an untracked ignored path while keeping a tracked file under the same ignore — wuji-api contract::folder::snapshot_tree_excluding_leaves_out_an_untracked_ignored_path
- Take a top-level tracked edit in a non-sparse working tree — tests/typed/snapshot_tree_excluding_plain_top_edit.rs::snapshot_tree_excluding_plain_top_edit
- Keep the base value of a tracked file outside the cone even when different on disk, while taking an in-cone change — tests/typed/snapshot_tree_excluding_cone.rs::snapshot_tree_excluding_cone
- Keep the base value of a tracked file outside the cone when absent from disk — tests/typed/snapshot_tree_excluding_cone.rs::snapshot_tree_excluding_cone
- Take a new file outside the cone and an in-cone change while keeping the base value of a tracked outside file — tests/typed/snapshot_tree_excluding_cone.rs::snapshot_tree_excluding_cone
- Keep the kinds of a base executable and link on disk, and take a new executable file as ExecutableFile (unix) — wuji-api contract::folder::snapshot_tree_excluding_keeps_executable_and_link_entries

## Git::sparse_add

- List both the existing and newly added sparse paths — wuji-api contract::folder::sparse_add_adds_a_path
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## Git::sparse_list

- List the chosen sparse paths after setting them — wuji-api contract::folder::sparse_set_then_sparse_list
- List both the existing and newly added sparse paths — wuji-api contract::folder::sparse_add_adds_a_path
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## Git::sparse_off

- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## Git::sparse_set

- List the chosen sparse paths after setting them — wuji-api contract::folder::sparse_set_then_sparse_list
- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Refuse an empty sparse path before Git — wuji-api contract::folder::sparse_set_refuses_an_empty_path
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- With no paths keep the top-level files, list no paths and leave status clean — tests/typed/sparse_no_paths.rs::sparse_set_with_no_paths_keeps_the_top_level_files
- Keep an untracked file under a path the new set drops — tests/typed/sparse_dropped_untracked.rs::sparse_set_keeps_an_untracked_file_under_a_dropped_path
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry the cone covers to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Remove a clean link that falls out of the cone (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## Git::status_paths

- Separate changed paths from untracked ones — wuji-api contract::folder::status_paths_names_changed_and_untracked
- List an unmerged path only as conflicted — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Leave an ignored file or folder out of untracked — wuji-api contract::folder::ignored_path_is_left_out_of_status
- Name the supplied folder on Git failure — tests/typed/folder_named_in_error.rs::folder_named_in_error
- Distinguish an existing non-repository from a missing folder — tests/typed/folder_named_in_error.rs::folder_named_in_error
- Keep the OS start failure and inaccessible folder in the unavailable reason — tests/typed/unavailable_reason.rs::unavailable_reason
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Report a mode-only change between HEAD, the index and the folder, a file replaced by a link, and list an untracked link (unix) — wuji-api contract::folder::status_paths_sees_mode_and_link_changes
- Report a plain file holding a tracked link's text as changed (a type change), and the link itself as clean (unix) — wuji-api contract::folder::status_paths_reports_a_plain_file_holding_a_link_text_changed
- Keep the index mode for a folder file on Windows, so a plain file under an executable entry is clean (windows; Nagatha's Windows run) — wuji-api contract::folder::status_paths_on_windows_keeps_the_index_mode

## Git::toplevel

- Return the absolute repository root — wuji-api contract::repo::toplevel_is_the_repository_folder
- A handle on a linked worktree answers that worktree's own folder — wuji-api contract::folder::linked_toplevel_is_its_own_folder

## Git::trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## Git::tree_entry

- Read back the supplied blob at its path — wuji-api contract::objects::tree_of_files_reads_back_through_tree_entry
- Return the blob ID for a file — wuji-api contract::objects::tree_entry_gives_a_files_blob
- Return None for an absent path — wuji-api contract::objects::tree_entry_absent_is_none
- Refuse a folder as a blob — wuji-api contract::objects::tree_entry_refuses_a_folder

## Git::tree_entry_kind

- Distinguish a file, a folder and an absent path — wuji-api contract::objects::tree_entry_kind_answers_file_folder_and_absent
- Distinguish executable files, links and nested repositories in Git trees — tests/typed/tree_entry_kind.rs::tree_entry_kind_reports_each_kind_and_absence

## Git::tree_entry_typed

- Return NotABlob for a folder — wuji-api contract::objects::tree_entry_typed_folder_is_not_a_blob

## Git::tree_of

- Peel a commit to its tree — wuji-api contract::objects::tree_of_a_commit_is_its_tree
- Return a tree ID unchanged — wuji-api contract::objects::tree_of_a_tree_is_itself
- Refuse a blob as a tree — wuji-api contract::objects::tree_of_a_blob_is_an_error
- Peel annotated tags and commits with non-UTF-8 messages — tests/typed/tree_of.rs::tree_of_peels_to_the_tree

## Git::tree_of_files

- Read back the supplied blob at its path — wuji-api contract::objects::tree_of_files_reads_back_through_tree_entry
- Build the empty tree from no files — wuji-api contract::objects::tree_of_files_none_is_the_empty_tree
- Refuse an invalid file path — wuji-api contract::objects::tree_of_files_refuses_a_bad_path
- Leave the real index unchanged — tests/typed/tree_of_files.rs::tree_of_files_writes_exactly_the_files
- Reject an absent blob — tests/typed/tree_of_files.rs::tree_of_files_writes_exactly_the_files
- Use Git’s empty tree ID for no files — tests/typed/tree_of_files.rs::tree_of_files_writes_exactly_the_files

## Git::tree_with_blobs

- Replace the selected file contents — wuji-api contract::objects::tree_with_blobs_replaces_contents
- Refuse a path absent from the base — wuji-api contract::objects::tree_with_blobs_refuses_a_path_the_base_lacks
- Return the base tree for no replacements — wuji-api contract::objects::tree_with_blobs_no_paths_is_the_base_tree
- Keep executable and link entries as the base holds them in tree_with_blobs and tree_with_paths_answered, and refuse a blob over a link — wuji-api contract::objects::tree_builders_keep_executable_and_link_entries
- Preserve executable mode and unrelated entries — tests/typed/tree_with_blobs.rs::tree_with_blobs_preserves_kinds_and_other_entries
- Refuse links and duplicate paths — tests/typed/tree_with_blobs.rs::tree_with_blobs_preserves_kinds_and_other_entries
- Refuse absent blob IDs — tests/typed/tree_with_blobs.rs::tree_with_blobs_preserves_kinds_and_other_entries
- Refuse a repeated path over the whole list before any per-path refusal, and a folder with “dir: the base tree holds a Folder, not a file” — wuji-api contract::objects::tree_with_blobs_refuses_repeats_first_then_each_kind

## Git::tree_with_paths_answered

- Replace selected entries, remove selected paths missing at source and keep the rest — wuji-api contract::objects::tree_with_paths_answered_takes_paths_from_from
- Refuse overlapping paths — wuji-api contract::objects::tree_with_paths_answered_refuses_overlapping_paths
- Accept commits for both input trees — tests/typed/tree_ish_writes.rs::tree_ish_writes_accept_commits_and_trees
- Return an unusable-path refusal for an empty path — tests/typed_refusals/tree_with_paths_answered.rs::tree_with_paths_answered_returns_selected_tree_or_unusable_refusal
- Report a killed Git process as a Git error — tests/typed_refusals/tree_with_paths_answered.rs::tree_with_paths_answered_reports_killed_git

## Git::update_refs

- Move all refs when the expected values match — wuji-api contract::refs::update_refs_moves_every_ref
- Report a stale ref and leave every ref unchanged — wuji-api contract::refs::update_refs_stale_moves_nothing
- Delete a ref with a zero new ID — wuji-api contract::refs::update_refs_deletes_a_ref
- Refuse deletion of a ref that must not exist, with no ref moved (ccvcslib) — tests/typed/update_refs.rs::update_refs
- Refuse a repeated ref name, with no ref moved (ccvcslib) — tests/typed/update_refs.rs::update_refs
- Refuse a name outside refs/, with no ref moved (ccvcslib) — tests/typed/update_refs.rs::update_refs
- Create an absent ref when the expected old ID is absent or all zero — tests/typed/update_refs.rs::update_refs

## Git::update_refs_labelled

- Move refs with a label just as without one — wuji-api contract::refs::update_refs_labelled_moves_as_update_refs
- Create a ref beside a same-id guard when the guard matches — wuji-api contract::refs::update_refs_labelled_same_id_guard_commits_both
- Leave both refs unchanged when the same-id guard is stale — wuji-api contract::refs::update_refs_labelled_same_id_guard_stale_moves_nothing
- Refuse a same-id guard whose ref was deleted after the read, creating nothing and leaving it absent — wuji-api contract::refs::update_refs_labelled_same_id_guard_deleted_moves_nothing
- Answer Updated without moving or creating refs when there are no updates — wuji-api contract::refs::update_refs_labelled_no_updates_moves_nothing
- Limit the operation label to the labelled Git invocation — tests/typed/op_label.rs::update_refs_labelled_passes_the_label_only_to_its_git_run

## Git::version

- Refuse Git 2.45.4 naming the floor — tests/runner/version.rs::git_version_reports_shimmed_release
- Accept Git 2.46.0 at the floor — tests/runner/version.rs::git_version_reports_shimmed_release
- Accept a vendor suffix at the floor — tests/runner/version.rs::git_version_reports_shimmed_release
- Return the installed release or name it in the floor refusal — tests/runner/version.rs::git_version_on_the_installed_git_returns_its_release_or_the_floor_refusal

## Git::with_trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## Git::worktree_add

- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove
- Create missing parents for detached and branch checkouts — tests/typed/worktree_add.rs::conversion_worktree_add
- Resolve relative targets against the repository — tests/typed/worktree_add.rs::conversion_worktree_add
- Accept an empty directory — tests/typed/worktree_add.rs::conversion_worktree_add
- Protect files in a nonempty directory — tests/typed/worktree_add.rs::conversion_worktree_add

## Git::worktree_fill

- Populate a linked worktree so its nested folder resolves the shared store — tests/typed/worktrees.rs::common_dir_from_a_linked_worktree_and_the_main_one_is_the_canonical_shared_store
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## Git::worktree_list

- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove
- Identify missing roots and detached copies — tests/typed/worktrees.rs::worktree_list_reads_moved_away_folders_relative_gitdirs_and_admin_dirs
- Resolve relative gitdirs and report admin directories — tests/typed/worktrees.rs::worktree_list_reads_moved_away_folders_relative_gitdirs_and_admin_dirs
- Keep a locked entry whose folder was renamed, as prunable, after git worktree prune — tests/typed/worktree_prune_locked.rs::worktree_list_keeps_a_locked_entry_through_prune
- Mark a linked worktree whose folder is gone, or whose parent is a plain file, as prunable and keep its entry; a present folder is not prunable — wuji-api contract::folder::worktree_list_marks_a_gone_folder_prunable
- Judge prunable on the root with links followed: a worktree added through a symlinked parent, and a removed folder replaced by a link that resolves, are not prunable (unix) — wuji-api contract::folder::worktree_list_judges_prunable_through_links

## Git::worktree_remove

- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove
- Resolve relative targets against the repository rather than the process directory — tests/typed/worktree_remove.rs::conversion_worktree_remove_relative
- Remove with force a worktree whose admin HEAD is forty zeros — tests/typed/worktree_remove_zero_head.rs::worktree_remove_takes_a_worktree_with_a_zero_admin_head
- Refuse removal without force of a worktree whose admin folder holds modules — tests/typed/worktree_remove_modules.rs::worktree_remove_refuses_a_worktree_with_a_modules_folder
- Without force, drop the entry of a linked worktree whose folder is gone — wuji-api contract::folder::worktree_remove_of_a_gone_folder_drops_its_entry
- Refuse with code 128 and "fatal: '<path>' is not a working tree" a present folder no worktree is registered at — wuji-api contract::folder::worktree_remove_of_an_unregistered_folder_is_refused
- Refuse the main working tree with code 128 even with force — tests/typed/worktree_add.rs::worktree_add_index_status_remove_and_fill
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## Git::write_blob

- Preserve binary data including NUL and the final newline — wuji-api contract::objects::write_blob_reads_back_exactly
- Store and retrieve an empty blob — wuji-api contract::objects::write_blob_empty_reads_back_empty
- Preserve CRLF and missing final newlines — tests/typed/write_blob.rs::write_blob_stores_bytes_exactly
- Return Git’s empty blob ID — tests/typed/write_blob.rs::write_blob_stores_bytes_exactly
- Leave the real index unchanged — tests/typed/write_blob.rs::write_blob_stores_bytes_exactly

## Git::write_blob_paths

- Replace a local edit in the files and index with the selected blob — wuji-api contract::folder::write_blob_paths_writes_over_a_local_edit
- Succeed with an empty path list and leave the index and working file unchanged — wuji-api contract::folder::write_blob_paths_no_paths_writes_nothing
- Accept tree, commit and annotated tag inputs — tests/typed/tree_ish_writes.rs::tree_ish_writes_accept_commits_and_trees
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write an executable entry as a runnable file (unix) — wuji-api contract::folder::write_blob_paths_writes_an_executable_runnable
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Called on an existing subfolder of a linked worktree, read and write each path below the subfolder (`b` from `sub` as `sub/b`), as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## IntoGitError::into_git_error

- Preserve an existing Git error unchanged — src/into_git_error_tests.rs::keeps_git_errors

## admin_dir_of

- Match an absolute gitdir to its admin folder, judged absolute by git's rule (wuji_types::git_reads_absolute), so a rooted gitdir without a drive is absolute on Windows — src/admin_dir_of_tests.rs::names_the_admin_folder_whose_gitdir_is_the_root
- Trim trailing whitespace from the gitdir text, and keep repeated separators as written, so a doubled slash does not match — src/admin_dir_of_tests.rs::names_the_admin_folder_whose_gitdir_is_the_root
- Resolve relative gitdir paths against their admin directories — src/admin_dir_of_tests.rs::names_the_admin_folder_whose_gitdir_is_the_root
- Reject a nonmatching root or missing .git suffix — src/admin_dir_of_tests.rs::names_the_admin_folder_whose_gitdir_is_the_root
- Select the matching entry among several folders — src/admin_dir_of_tests.rs::names_the_admin_folder_whose_gitdir_is_the_root

## blob_entry_kind

- Preserve regular file mode — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind
- Preserve executable mode — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind
- Refuse absent paths — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind
- Refuse links — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind
- Refuse folders — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind
- Refuse nested repositories — src/blob_entry_kind_tests.rs::chooses_or_refuses_each_kind

## commit_info_from_details

- Read a root with no parents — src/commit_info_from_details_tests.rs::converts_commit_details
- Keep a single parent — src/commit_info_from_details_tests.rs::converts_commit_details
- Preserve parent order and an empty author date — src/commit_info_from_details_tests.rs::converts_commit_details
- Keep a non-ASCII message — src/commit_info_from_details_tests.rs::converts_commit_details
- Reject invalid tree IDs — src/commit_info_from_details_tests.rs::converts_commit_details
- Reject invalid parent IDs — src/commit_info_from_details_tests.rs::converts_commit_details

## excludes_for_vcs

- Preserve one or more excluded folder components — src/excludes_for_vcs_tests.rs::converts_excludes_kind_for_kind
- Pass literal path characters without interpreting patterns — src/excludes_for_vcs_tests.rs::converts_excludes_kind_for_kind
- Leave path validation to the tree writer — src/excludes_for_vcs_tests.rs::converts_excludes_kind_for_kind
- Preserve exclusion order — src/excludes_for_vcs_tests.rs::keeps_exclude_order

## fetch_ref_outcome_from_fetch

- Report a completed fetch — src/fetch_ref_outcome_from_fetch_tests.rs::converts_fetch_outcomes
- Distinguish a missing source — src/fetch_ref_outcome_from_fetch_tests.rs::converts_fetch_outcomes

## folder_move_outcome_from_vcs

- Report a completed move — src/folder_move_outcome_from_vcs_tests.rs::converts_move_outcomes
- Preserve the order of blocking paths on refusal — src/folder_move_outcome_from_vcs_tests.rs::converts_move_outcomes

## git_error_from_vcs_error

- Keep exit status, arguments and stderr on failure — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Keep refusals without an exit status — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Map a non-repository to exit 128 — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Report an unavailable executable — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Report cancellation and deadline expiry even with locks left — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Append signal and command to partial stderr — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Report a signal without prior stderr — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Preserve the OS start error and retry count as the unavailable reason — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Do not infer an OS error from message text — src/git_error_from_vcs_error_tests.rs::converts_vcs_errors
- Distinguish unavailable and stopped Git from a non-repository or an ordinary failure — src/git_error_from_vcs_error_tests.rs::identifies_unavailable_vcs_errors

## git_error_in_folder

- Prefix failed commands with the folder — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- Name the folder on a non-repository error — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- Retain signal classification after adding the folder — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- Leave refusals and unavailable Git unprefixed — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- A gone folder after NotAWorkingCopy answers the no-folder refusal — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- A standing folder after NotAWorkingCopy keeps `-C <folder>` with code 128 — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- A gone folder after a failed start answers the no-folder refusal — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran
- A standing folder after a failed start keeps the could-not-be-run error — src/git_error_in_folder_tests.rs::git_error_in_folder_names_the_folder_only_where_git_ran

## hooked_commit_outcome_from_vcs

- Return a signed or unsigned commit and message — src/hooked_commit_outcome_from_vcs_tests.rs::converts_hooked_commits
- Keep pre-commit refusal details — src/hooked_commit_outcome_from_vcs_tests.rs::converts_hooked_commits
- Keep a killed commit-msg hook distinct — src/hooked_commit_outcome_from_vcs_tests.rs::converts_hooked_commits
- Report signing failure with or without output — src/hooked_commit_outcome_from_vcs_tests.rs::converts_hooked_commits
- Reject an invalid commit ID — src/hooked_commit_outcome_from_vcs_tests.rs::converts_hooked_commits

## config_setting_from_vcs

- Return None for an unset key — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Keep system scope — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Keep global scope — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Keep local scope — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Keep worktree scope — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Preserve empty values and line breaks — src/config_setting_from_vcs_tests.rs::reads_each_answer
- Propagate lookup failure — src/config_setting_from_vcs_tests.rs::reads_each_answer

## index_tree_from_outcome

- Parse the index tree ID — src/index_tree_from_outcome_tests.rs::converts_index_tree_outcomes
- Keep unmerged paths in order — src/index_tree_from_outcome_tests.rs::converts_index_tree_outcomes

## label_for_vcs

- Leave an absent label unset — src/label_for_vcs_tests.rs::converts_labels
- Keep the label name and value — src/label_for_vcs_tests.rs::converts_labels
- Keep an empty value — src/label_for_vcs_tests.rs::converts_labels
- Pass names through for library validation — src/label_for_vcs_tests.rs::converts_labels

## listing_from_query

- Resolve both log range endpoints and preserve path filters — src/listing_from_query_tests.rs::converts_baseline_queries
- Resolve diff endpoints in order — src/listing_from_query_tests.rs::converts_baseline_queries
- Keep working-copy diff paths without resolving revisions — src/listing_from_query_tests.rs::converts_baseline_queries
- Accept unfiltered status — src/listing_from_query_tests.rs::converts_baseline_queries
- Refuse malformed or incomplete ranges — src/listing_from_query_tests.rs::converts_baseline_queries
- Refuse empty revisions, colons and NUL in revision names — src/listing_from_query_tests.rs::converts_baseline_queries
- Refuse empty or non-UTF-8 paths — src/listing_from_query_tests.rs::converts_baseline_queries
- Refuse filtered status — src/listing_from_query_tests.rs::converts_baseline_queries
- Pass path NUL through to the library — src/listing_from_query_tests.rs::converts_baseline_queries
- Propagate resolver errors at either endpoint — src/listing_from_query_tests.rs::converts_baseline_queries

## merge_tree_args

- Build the merge-tree args in the spec's order, with --merge-base only when a base is given — src/merge_tree_args_tests.rs::builds_merge_tree_args

## merge_tree_outcome_from_merge

- Return the clean tree ID — src/merge_tree_outcome_from_merge_tests.rs::converts_merge_outcomes
- Keep the conflicted tree and path order — src/merge_tree_outcome_from_merge_tests.rs::converts_merge_outcomes
- Refuse a conflict that names no path as a Git failure with the merge's args, code 1 and its fixed stderr — src/merge_tree_outcome_from_merge_tests.rs::converts_merge_outcomes

## nested_pins_from_vcs

- Keep pin order and paths — src/nested_pins_from_vcs_tests.rs::converts_nested_pins
- Return an empty list for no pins — src/nested_pins_from_vcs_tests.rs::converts_nested_pins
- Reject an invalid pinned commit ID — src/nested_pins_from_vcs_tests.rs::converts_nested_pins

## no_nul

- Accept text without NUL — src/no_nul_tests.rs::text_without_nul_passes
- Accept empty text — src/no_nul_tests.rs::empty_text_passes
- Name the input and its value on embedded NUL — src/no_nul_tests.rs::nul_is_refused_naming_what_and_the_text
- Reject a final NUL — src/no_nul_tests.rs::trailing_nul_is_refused

## oid_from_revision

- Accept SHA-1 IDs — src/oid_from_revision_tests.rs::converts_revision_to_oid
- Accept SHA-256 IDs — src/oid_from_revision_tests.rs::converts_revision_to_oid
- Reject short or empty revisions — src/oid_from_revision_tests.rs::converts_revision_to_oid
- Reject uppercase hex — src/oid_from_revision_tests.rs::converts_revision_to_oid

## path_from_repo

- Leave absolute paths alone — src/path_from_repo_tests.rs::makes_the_path_absolute_against_the_repository
- Resolve relative paths against the repository — src/path_from_repo_tests.rs::makes_the_path_absolute_against_the_repository
- Keep parent components as written — src/path_from_repo_tests.rs::makes_the_path_absolute_against_the_repository

## path_kind_from_entry_kind

- Treat regular files, executables and links as files — src/path_kind_from_entry_kind_tests.rs::converts_entry_kind_to_path_kind
- Preserve folders — src/path_kind_from_entry_kind_tests.rs::converts_entry_kind_to_path_kind
- Map nested repositories to gitlinks — src/path_kind_from_entry_kind_tests.rs::converts_entry_kind_to_path_kind

## paths_from_changes

- Keep an empty change list empty — src/paths_from_changes_tests.rs::converts_changed_paths
- Keep added, changed and deleted paths in order — src/paths_from_changes_tests.rs::converts_changed_paths
- Preserve special path characters — src/paths_from_changes_tests.rs::converts_changed_paths

## peeled_tree

- Return the peeled tree — src/peeled_tree_tests.rs::peels_each_answer
- Propagate read-tree and non-repository errors — src/peeled_tree_tests.rs::peels_each_answer
- Convert a refused peel to an error — src/peeled_tree_tests.rs::peels_each_answer

## push_outcome_from_vcs

- Report a pushed ref — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes
- Report an up-to-date ref — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes
- Identify stale leases — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes
- Identify non-fast-forward refusals — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes
- Identify hook refusals — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes
- Retain other refusal details — src/push_outcome_from_vcs_tests.rs::converts_push_outcomes

## ref_list_from_values

- Preserve names including HEAD and ID order — src/ref_list_from_values_tests.rs::converts_ref_values
- Return an empty list for no refs — src/ref_list_from_values_tests.rs::converts_ref_values
- Reject malformed IDs — src/ref_list_from_values_tests.rs::converts_ref_values

## ref_moves_from_updates

- Require the old value for an update — src/ref_moves_from_updates_tests.rs::converts_updates_to_moves
- Require absence for missing or zero old IDs — src/ref_moves_from_updates_tests.rs::converts_updates_to_moves
- Delete on zero SHA-1 or SHA-256 new IDs — src/ref_moves_from_updates_tests.rs::converts_updates_to_moves
- Represent deletion with a must-not-exist condition — src/ref_moves_from_updates_tests.rs::converts_updates_to_moves
- Keep update order — src/ref_moves_from_updates_tests.rs::keeps_update_order

## ref_pushes_from_push_refs

- Use fast-forward protection for an unleased set — src/ref_pushes_from_push_refs_tests.rs::converts_push_refs_to_pushes
- Require absence for a new leased ref — src/ref_pushes_from_push_refs_tests.rs::converts_push_refs_to_pushes
- Preserve a specific lease on set and delete — src/ref_pushes_from_push_refs_tests.rs::converts_push_refs_to_pushes
- Convert unleased deletion — src/ref_pushes_from_push_refs_tests.rs::converts_push_refs_to_pushes
- Keep push order — src/ref_pushes_from_push_refs_tests.rs::keeps_ref_order

## replay_available_from_vcs

- Preserve positive and negative probe answers — src/replay_available_from_vcs_tests.rs::converts_replay_answers
- Treat help exit 129 as unsupported — src/replay_available_from_vcs_tests.rs::converts_replay_answers
- Propagate other exits, unusable help, non-repository and unavailable errors — src/replay_available_from_vcs_tests.rs::converts_replay_answers

## replay_outcome_from_vcs

- Report conflict — src/replay_outcome_from_vcs_tests.rs::converts_replay_outcomes
- Return an empty proposal for no moves — src/replay_outcome_from_vcs_tests.rs::converts_replay_outcomes
- Preserve proposed order and old values — src/replay_outcome_from_vcs_tests.rs::converts_replay_outcomes
- Refuse a proposed deletion — src/replay_outcome_from_vcs_tests.rs::refuses_a_proposed_delete

## signed_commit_from_vcs

- Return the ID of a signed or unsigned commit — src/signed_commit_from_vcs_tests.rs::converts_signed_commit_outcomes
- Report a failed signature with or without output — src/signed_commit_from_vcs_tests.rs::converts_signed_commit_outcomes
- Reject an invalid commit ID — src/signed_commit_from_vcs_tests.rs::converts_signed_commit_outcomes

## signing_failure_error

- Use the bare signing refusal for empty output — src/signing_failure_error_tests.rs::signing_failure_error_cases
- Preserve punctuation, newlines and indentation in signer output — src/signing_failure_error_tests.rs::signing_failure_error_cases

## status_paths_from_changes

- Handle empty status — src/status_paths_from_changes_tests.rs::converts_working_copy_changes
- Preserve order within changed, untracked and conflicted lists — src/status_paths_from_changes_tests.rs::converts_working_copy_changes

## tree_entry_blob

- Return None for absence — src/tree_entry_blob_tests.rs::converts_tree_entry_to_blob
- Return blob IDs for files, executables and links — src/tree_entry_blob_tests.rs::converts_tree_entry_to_blob
- Report a folder as a non-blob tree — src/tree_entry_blob_tests.rs::converts_tree_entry_to_blob
- Report a nested repository as a non-blob commit — src/tree_entry_blob_tests.rs::converts_tree_entry_to_blob
- Report an invalid file ID as a Git error — src/tree_entry_blob_tests.rs::converts_tree_entry_to_blob

## tree_entry_kind_from_revision_entry_kind

- Preserve regular file kind — src/tree_entry_kind_from_revision_entry_kind_tests.rs::converts_revision_entry_kind_one_for_one
- Preserve executable kind — src/tree_entry_kind_from_revision_entry_kind_tests.rs::converts_revision_entry_kind_one_for_one
- Preserve link kind — src/tree_entry_kind_from_revision_entry_kind_tests.rs::converts_revision_entry_kind_one_for_one
- Preserve nested repository kind — src/tree_entry_kind_from_revision_entry_kind_tests.rs::converts_revision_entry_kind_one_for_one
- Preserve folder kind — src/tree_entry_kind_from_revision_entry_kind_tests.rs::converts_revision_entry_kind_one_for_one

## tree_with_paths_answer_from_vcs

- Read a valid tree ID — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Report a malformed ID as unreadable — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Keep unusable path details — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Keep noncanonical path details — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Keep both overlapping paths — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Identify a folder in the source — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Identify a folder in the base — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Classify malformed or empty answers as unreadable — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Keep exits and signals as Git errors regardless of wording — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers
- Keep temporary folder failures, unavailable Git and non-repository errors distinct from unreadable answers — src/tree_with_paths_answer_from_vcs_tests.rs::converts_tree_with_paths_answers

## update_refs_outcome_from_move

- Report a completed transaction — src/update_refs_outcome_from_move_tests.rs::converts_move_outcomes
- Identify the stale ref — src/update_refs_outcome_from_move_tests.rs::converts_move_outcomes

## usable_worktree_path

- Accept relative worktree paths — src/usable_worktree_path_tests.rs::relative_path_passes
- Accept non-UTF-8 worktree paths on Unix — src/usable_worktree_path_tests.rs::non_utf8_path_passes
- Refuse empty worktree paths — src/usable_worktree_path_tests.rs::empty_path_is_refused
- Name paths containing NUL in the refusal — src/usable_worktree_path_tests.rs::nul_in_path_is_refused_naming_it

## vcs_person

- Pass the supplied date through unchanged — src/vcs_person_tests.rs::converts_people
- Keep an explicitly empty date — src/vcs_person_tests.rs::converts_people
- Use the current UTC instant when no date is supplied — src/vcs_person_tests.rs::converts_people

## windows_form

- Use backslashes for Windows folder paths only — src/windows_form_tests.rs::windows_form_backslashes_folder_paths_on_windows_only

## with_backslashes

- Replace every forward slash including UNC separators — src/with_backslashes_tests.rs::with_backslashes_turns_each_forward_slash_into_a_backslash
- Keep names without separators and non-ASCII characters intact — src/with_backslashes_tests.rs::with_backslashes_turns_each_forward_slash_into_a_backslash

## worktrees_from_siblings

- Keep the main branch and HEAD — src/worktrees_from_siblings_tests.rs::derives_each_worktree_from_its_sibling
- Identify a bare store without HEAD — src/worktrees_from_siblings_tests.rs::derives_each_worktree_from_its_sibling
- Identify a detached copy and its admin folder — src/worktrees_from_siblings_tests.rs::derives_each_worktree_from_its_sibling
- Mark a missing root prunable — src/worktrees_from_siblings_tests.rs::derives_each_worktree_from_its_sibling
- Keep sibling order — src/worktrees_from_siblings_tests.rs::keeps_order_and_refuses_a_revision_that_is_not_a_full_id
- Refuse a shortened revision — src/worktrees_from_siblings_tests.rs::keeps_order_and_refuses_a_revision_that_is_not_a_full_id

## in_folder

- A folder removed during the run answers the no-folder refusal — src/in_folder_tests.rs::in_folder_answers_no_folder_when_the_folder_goes_during_the_run
