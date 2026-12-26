# wuji-api conditions

## GitRepo::repo

- Answer the folder the handle was made on — wuji-api contract::repo::toplevel_is_the_repository_folder

## GitRepo::at

- No case: the wave 1 suite uses the handle supplied by the factory; gitio — tests/typed/at.rs::at

## GitRepo::toplevel

- Return the absolute repository root — wuji-api contract::repo::toplevel_is_the_repository_folder
- A handle on a linked worktree answers that worktree's own folder, and the main handle still answers the repository root — src/contract/folder/linked_toplevel_is_its_own_folder.rs::linked_toplevel_is_its_own_folder
- A handle on an existing subfolder of a linked worktree, named through a symlinked parent, answers the linked worktree's folder (unix) — wuji-api contract::folder::a_linked_subfolder_through_a_link_answers_its_linked_folder

## GitRepo::git_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir
- A linked worktree's absolute Git directory is its own admin dir under the shared store's worktrees, the same one worktree_list gives — wuji-api contract::folder::git_dir_of_a_linked_worktree_is_its_admin_dir
- A missing folder is refused with the no-folder refusal naming it (`is_no_folder()`) — wuji-api contract::repo::git_dir_of_a_missing_folder_is_no_folder
- An existing subfolder of a linked worktree, named through a symlinked parent, answers the linked worktree's admin dir (unix) — wuji-api contract::folder::a_linked_subfolder_through_a_link_answers_its_linked_folder

## GitRepo::common_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir

## GitRepo::hooks_path

- No case: a stand-in has no hooks folder from config; gitio — tests/typed/hooks_path.rs::hooks_path

## GitRepo::hooks_path_setting

- Return None when no hooks path is configured — wuji-api contract::repo::hooks_path_setting_unset_is_none

## GitRepo::config_setting

- Return None when the key is not configured — wuji-api contract::repo::config_setting_unset_is_none

## GitRepo::version

- No case: a stand-in has no installed git release; gitio — tests/runner/version.rs::git_version_reports_shimmed_release

## GitRepo::output_chars

- No case: a stand-in does not hold git's output text; gitio — tests/typed/output_chars.rs::output_chars

## repo_bare

- At the top of a bare store, toplevel fails with exit code 128 and Git's work-tree refusal — src/contract/repo_bare/bare_toplevel_refuses.rs::bare_toplevel_refuses
- The first worktree entry is bare — src/contract/repo_bare/bare_toplevel_refuses.rs::bare_toplevel_refuses
- git_dir of the store top and common_dir both answer the store folder itself — src/contract/repo_bare/bare_toplevel_refuses.rs::bare_toplevel_refuses
- A linked folder of a bare store answers its own folder as toplevel while the store top still refuses — src/contract/repo_bare/bare_linked_toplevel_is_its_own_folder.rs::bare_linked_toplevel_is_its_own_folder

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

## GitRefs::check_ref_format

- Accept a valid full ref name — wuji-api contract::refs::check_ref_format_valid_is_true
- Return false for an invalid name — wuji-api contract::refs::check_ref_format_invalid_is_false

## GitRefs::update_refs

- Move all refs when the expected values match — wuji-api contract::refs::update_refs_moves_every_ref
- Report a stale ref and leave every ref unchanged — wuji-api contract::refs::update_refs_stale_moves_nothing
- Delete a ref with a zero new ID — wuji-api contract::refs::update_refs_deletes_a_ref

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

- Refuse a message holding NUL with “message contains NUL” and no exit code — wuji-api contract::objects::commit_tree_refuses_a_nul_message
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
- Refuse a path absent from the base — wuji-api contract::objects::tree_with_blobs_refuses_a_path_the_base_lacks
- Return the base tree for no replacements — wuji-api contract::objects::tree_with_blobs_no_paths_is_the_base_tree
- Keep executable and link entries as the base holds them in tree_with_blobs and tree_with_paths_answered, and refuse a blob over a link — wuji-api contract::objects::tree_builders_keep_executable_and_link_entries
- Refuse a repeated path over the whole list before any per-path refusal, and a folder with “dir: the base tree holds a Folder, not a file” — wuji-api contract::objects::tree_with_blobs_refuses_repeats_first_then_each_kind

## GitObjects::tree_with_paths_answered

- Replace selected entries, remove selected paths missing at source and keep the rest — wuji-api contract::objects::tree_with_paths_answered_takes_paths_from_from
- Refuse overlapping paths — wuji-api contract::objects::tree_with_paths_answered_refuses_overlapping_paths

## GitObjects::trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## GitObjects::with_trailers

- Recover added trailer keys and values from the resulting message — wuji-api contract::objects::trailers_round_trip_through_with_trailers

## GitObjects::disk_usage_only

- Return zero for no refs — wuji-api contract::objects::disk_usage_only_no_refs_is_zero
- Refuse a short ref name without an exit code — wuji-api contract::objects::disk_usage_only_refuses_a_short_name
- Refuse a ref containing `..` or whitespace without an exit code — wuji-api contract::objects::disk_usage_only_refuses_a_bad_character
- Return an error for an unknown ref — wuji-api contract::objects::disk_usage_only_unknown_ref_is_an_error
- Return a positive byte count for a lone ref pointing to a commit with a file — wuji-api contract::objects::disk_usage_only_lone_ref_is_more_than_zero

## GitHistory::is_ancestor

- No case: the history suite has no is_ancestor case in wave 1; gitio — tests/typed/is_ancestor.rs::is_ancestor

## GitHistory::merge_base

- Return the shared ancestor of two branches — wuji-api contract::history::merge_base_of_two_branches
- Return None for unrelated histories — wuji-api contract::history::merge_base_of_unrelated_is_none

## GitHistory::rev_list

- Return commits in the range oldest first — wuji-api contract::history::rev_list_is_oldest_first

## GitHistory::first_parent_list

- No case: the history suite has no first_parent_list case in wave 1; gitio — tests/typed/first_parent_list.rs::first_parent_list

## GitHistory::changed_files

- Name the paths that differ between the trees — wuji-api contract::history::changed_files_names_differing_paths
- Name both paths of a file moved with identical content — wuji-api contract::history::changed_files_names_differing_paths
- Name a path whose mode alone changed, including a file made a link — wuji-api contract::history::changed_files_names_a_mode_only_change

## GitHistory::patch_id

- Assign the same ID to the same change on different bases — wuji-api contract::history::patch_id_same_change_same_id_on_any_base
- Return None for an empty change — wuji-api contract::history::patch_id_empty_change_is_none
- Give a mode-only commit an id, different from the reverse mode change — wuji-api contract::history::patch_id_of_a_mode_only_commit_is_some

## GitHistory::range_diff_ranges

- No case: a stand-in does not hold git’s range-diff text; gitio — tests/typed/range_diff_ranges.rs::range_diff_ranges

## GitHistory::merge_tree

- Combine changes to different paths cleanly — wuji-api contract::history::merge_tree_different_paths_is_clean
- Accept identical changes on both sides without conflict — wuji-api contract::history::merge_tree_same_change_both_sides_is_clean
- Report the path changed differently on both sides as conflicted — wuji-api contract::history::merge_tree_different_changes_one_path_is_conflicted
- Merge a mode-only change on one side, the other side unchanged, cleanly, keeping the executable entry — wuji-api contract::history::merge_tree_mode_only_change_is_clean_and_keeps_executable

## GitHistory::replay

- Return the proposed move onto the new base without moving the ref — wuji-api contract::history::replay_onto_a_new_base
- Report a conflict without moving the ref — wuji-api contract::history::replay_conflicting_is_conflicted
- Refuse a merge commit in the range with code 128 and git's text, without moving the ref — wuji-api contract::history::replay_refuses_a_merge_commit

## GitHistory::replay_available

- Answer true where replay runs — wuji-api contract::history::replay_onto_a_new_base

## GitRemote::fetch_ref

- Copy the source ref and its objects — wuji-api contract::remote::fetch_ref_copies_a_ref
- Report MissingSource for a missing remote ref — wuji-api contract::remote::fetch_ref_missing_source
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable

## GitRemote::ls_remote

- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- List every ref under a glob at any depth, not a sibling sharing its prefix, only the named ref for an exact pattern, and a ref by its tail at a whole path boundary — wuji-api contract::remote::ls_remote_glob_lists_the_refs_under_it

## GitRemote::push_labelled

- Create the remote ref with its objects — wuji-api contract::remote::push_labelled_sets_a_ref
- Report UpToDate for an unchanged ref — wuji-api contract::remote::push_labelled_up_to_date
- Refuse a stale lease and keep the remote ref — wuji-api contract::remote::push_labelled_stale_lease_is_refused
- Leave all remote refs unchanged on one atomic refusal — wuji-api contract::remote::push_labelled_atomic_one_refused_refuses_all
- Create a remote ref beside a matching same-id guard in an atomic push — wuji-api contract::remote::push_labelled_atomic_same_id_guard_pushes_both
- Refuse both requests and leave the remote unchanged when the same-id guard is stale — wuji-api contract::remote::push_labelled_atomic_same_id_guard_stale_refuses_all
- Answer code 128 and git's text, read as unreachable, for an unknown remote name — wuji-api contract::remote::unknown_remote_name_is_unreachable
- Move no remote-tracking ref when a ref is refused by a stale lease or as non-fast-forward, or when an atomic push with one ref refused lands none — wuji-api contract::remote::push_labelled_refused_moves_no_tracking_ref

## GitRemote::remote_push_urls

- No case: the remote suite has no remote_push_urls case in wave 1; gitio — tests/typed/remote_push_urls.rs::remote_push_urls

## GitFolder::head

- Answer a folder named through a symlinked parent with the real folder's branch and commit (unix) — wuji-api contract::folder::a_folder_through_a_symlinked_parent_answers_as_its_real_path
- Answer an existing subfolder of a linked worktree named through a symlinked parent with that worktree's branch and commit (unix) — wuji-api contract::folder::a_linked_subfolder_through_a_link_answers_its_linked_folder
- Return the checked-out branch ref and commit — wuji-api contract::folder::head_names_the_branch_and_commit

## GitFolder::put_on_branch

- No case: the folder suite does not check the label; gitio — tests/typed/op_label.rs::put_on_branch_passes_the_label_to_the_reference_transaction_hook
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Called on an existing subfolder of a linked worktree, put that worktree on the branch — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::status_paths

- Separate changed paths from untracked ones — wuji-api contract::folder::status_paths_names_changed_and_untracked
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- List an unmerged path only as conflicted — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Leave an ignored file or folder out of untracked — wuji-api contract::folder::ignored_path_is_left_out_of_status
- Report a mode-only change between HEAD, the index and the folder, a file replaced by a link, and list an untracked link (unix) — wuji-api contract::folder::status_paths_sees_mode_and_link_changes
- Report a plain file holding a tracked link's text as changed (a type change), and the link itself as clean (unix) — wuji-api contract::folder::status_paths_reports_a_plain_file_holding_a_link_text_changed
- Keep a tracked link whose target holds "/", written through the tree, clean on every OS — wuji-api contract::folder::status_paths_keeps_a_link_with_a_slash_target_clean
- Keep the index mode for a folder file on Windows, so a plain file under an executable entry is clean (windows; Nagatha's Windows run) — wuji-api contract::folder::status_paths_on_windows_keeps_the_index_mode

## GitFolder::path_kind

- No case: the folder suite has no path lookup case in wave 1; gitio — tests/typed/path_kind.rs::path_kind

## GitFolder::index_tree

- Return the staged tree even when the working file differs — wuji-api contract::folder::set_index_leaves_the_files
- Return the unchanged index after an empty path list — wuji-api contract::folder::write_blob_paths_no_paths_writes_nothing
- Return the replacement tree after writing over a local edit — wuji-api contract::folder::write_blob_paths_writes_over_a_local_edit
- Return the new tree after a successful folder move — wuji-api contract::folder::folder_move_moves_index_and_files
- Return the old tree after a folder move is refused — wuji-api contract::folder::folder_move_refuses_over_a_local_edit
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse an unmerged index as Unmerged naming the path — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Return the tree set_index wrote through an existing subfolder of the linked worktree — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::set_index

- Replace the index without changing working files — wuji-api contract::folder::set_index_leaves_the_files
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Called on an existing subfolder of a linked worktree, replace that worktree's index — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::folder_move_with_receipts

- Take a stale untracked receipt only when the predicate matches, writing the new tree's bytes over it, keeping HEAD unchanged — wuji-api contract::folder::folder_move_takes_receipts
- Take an identical untracked file but refuse a differing one without moving the index — wuji-api contract::folder::folder_move_takes_identical_untracked
- Move the index and files without moving HEAD — wuji-api contract::folder::folder_move_moves_index_and_files
- Refuse to overwrite a local edit and leave index and files unchanged — wuji-api contract::folder::folder_move_refuses_over_a_local_edit
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse to move over an unmerged index with code 128 — wuji-api contract::folder::conflicted_index_is_reported_and_refused
- Write a mode-only move, leaving the file runnable and held by the index, and refuse an untracked file with the same bytes and another mode (unix) — wuji-api contract::folder::folder_move_writes_a_mode_only_change
- Replace a tracked file with a symbolic link naming its target when the new tree holds a link there (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## GitFolder::write_blob_paths

- Replace a local edit in the files and index with the selected blob — wuji-api contract::folder::write_blob_paths_writes_over_a_local_edit
- Succeed with an empty path list and leave the index and working file unchanged — wuji-api contract::folder::write_blob_paths_no_paths_writes_nothing
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write an executable entry as a runnable file (unix) — wuji-api contract::folder::write_blob_paths_writes_an_executable_runnable
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Called on an existing subfolder of a linked worktree, read and write each path below the subfolder (`b` from `sub` as `sub/b`), as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::snapshot_tree_excluding

- Omit new files under a folder of the excluded name at the top and at any depth, and take a file named like the folder — wuji-api contract::folder::snapshot_tree_excluding_leaves_out_an_excluded_folder
- Leave out an untracked ignored path while keeping a tracked file under the same ignore — wuji-api contract::folder::snapshot_tree_excluding_leaves_out_an_untracked_ignored_path
- Keep the kinds of a base executable and link on disk, and take a new executable file as ExecutableFile (unix) — wuji-api contract::folder::snapshot_tree_excluding_keeps_executable_and_link_entries

## GitFolder::commit_with_hooks

- With no hooks return the commit and unchanged message — wuji-api contract::folder::commit_with_hooks_with_no_hooks_commits
- Answer Refused with the hook's name, exit code and output when a hook refuses — wuji-api contract::folder::commit_with_hooks_with_a_refusing_hook_is_refused

## GitFolder::sparse_set

- Populate a new linked worktree with the full index and a clean sparse checkout — wuji-api contract::folder::sparse_set_writes_the_covered_files
- Keep the linked worktree selection active through a fill — wuji-api contract::folder::worktree_fill_writes_the_whole_tree
- List the chosen sparse paths after setting them — wuji-api contract::folder::sparse_set_then_sparse_list
- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Refuse an empty sparse path before Git — wuji-api contract::folder::sparse_set_refuses_an_empty_path
- Keep the files directly inside a parent folder of a listed path — wuji-api contract::folder::sparse_set_keeps_files_inside_a_parent
- Store and match the paths normalized as git does (`a//b` as `a/b`, `./c` as `c`, `other/..` dropped) — wuji-api contract::folder::sparse_set_normalizes_the_paths
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- Write a link entry the cone covers to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Remove a clean link that falls out of the cone (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link
- Called on an existing subfolder of a linked worktree, set that worktree's cone with each path below the subfolder (`one` from `sub` as `sub/one`), as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::sparse_list

- List the chosen sparse paths after setting them — wuji-api contract::folder::sparse_set_then_sparse_list
- List both the existing and newly added sparse paths — wuji-api contract::folder::sparse_add_adds_a_path
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- List the linked worktree's paths as set and added through its subfolder — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree

## GitFolder::sparse_add

- Leave the linked worktree clean after widening its selection — wuji-api contract::folder::sparse_set_writes_the_covered_files
- List both the existing and newly added sparse paths — wuji-api contract::folder::sparse_add_adds_a_path
- Refuse a folder that is not sparse with git's code 128 and change nothing — wuji-api contract::folder::sparse_add_refuses_a_folder_that_is_not_sparse
- Store the added paths normalized as git does (`c/../other/` as `other`) — wuji-api contract::folder::sparse_set_normalizes_the_paths
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Refuse a path naming a tracked file with git's not-a-directory text, code 128, the list kept — wuji-api contract::folder::sparse_set_refuses_a_tracked_file
- Called on an existing subfolder of a linked worktree, add each path below the subfolder to that worktree's cone, as git does — wuji-api contract::folder::writers_on_a_linked_subfolder_act_on_its_worktree
- Called on a subfolder, refuse a path starting with `/` with code 128 and leave the cone, as git does — wuji-api contract::folder::a_leading_slash_path_from_a_subfolder_is_refused

## GitFolder::is_sparse

- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Report a cone covering every tracked path as not sparse — wuji-api contract::folder::is_sparse_false_when_the_cone_covers_every_path

## GitFolder::sparse_off

- Report sparse mode after setting paths and whole mode after disabling it — wuji-api contract::folder::is_sparse_after_set_and_off
- Write the whole tree, keeping local edits — wuji-api contract::folder::sparse_off_writes_the_whole_tree
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## GitFolder::nested_pins

- Return an empty list when the index has no nested repositories — wuji-api contract::folder::nested_pins_none_is_empty
- Answer a linked folder's planted pin there and none at the top — wuji-api contract::folder::nested_pins_answers_a_pinned_folder
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::worktree_add

- Register the branch and HEAD with an empty index and every HEAD path changed — wuji-api contract::folder::worktree_add_leaves_the_folder_empty
- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove

## GitFolder::worktree_list

- Mark a linked worktree whose folder is gone, or whose parent is a plain file, as prunable and keep its entry; a present folder is not prunable — wuji-api contract::folder::worktree_list_marks_a_gone_folder_prunable
- Judge prunable on the root with links followed: a worktree added through a symlinked parent, and a removed folder replaced by a link that resolves, are not prunable (unix) — wuji-api contract::folder::worktree_list_judges_prunable_through_links
- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove

## GitFolder::worktree_remove

- Refuse removal without force with code 128 before filling a worktree with HEAD files — wuji-api contract::folder::worktree_add_leaves_the_folder_empty
- Allow removal without force after filling and disabling sparse checkout — wuji-api contract::folder::worktree_fill_writes_the_whole_tree
- List the linked folder with its branch and HEAD after creation and only the original after removal — wuji-api contract::folder::worktree_add_list_remove
- Without force, drop the entry of a linked worktree whose folder is gone — wuji-api contract::folder::worktree_remove_of_a_gone_folder_drops_its_entry
- Refuse with code 128 and "fatal: '<path>' is not a working tree" a present folder no worktree is registered at — wuji-api contract::folder::worktree_remove_of_an_unregistered_folder_is_refused
- Refuse with code 128 and "fatal: '<path>' is not a working tree" a subfolder of a linked worktree named through a symlinked parent, and keep the worktree listed (unix) — wuji-api contract::folder::worktree_remove_of_a_linked_subfolder_is_refused
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent

## GitFolder::worktree_fill

- Write all of HEAD and set the full index while keeping the sparse list — wuji-api contract::folder::worktree_fill_writes_the_whole_tree
- Answer a folder named through a symlinked parent as the real folder (unix) — wuji-api contract::folder::folder_methods_answer_through_a_symlinked_parent
- Write a link entry to disk as a symbolic link naming its target (unix) — wuji-api contract::folder::a_link_entry_is_written_to_disk_as_a_link

## GitFolder::maintenance

- Complete maintenance without changing a ref — wuji-api contract::folder::maintenance_succeeds

## StoreOwner::store

- Answer the OplogStore of a fresh, empty owner, so a case may ask two traits of one store — wuji-api contract::op_log_file, lock_files, pid_probe, this_process, clock and entropy (every store suite)

## OpLogFile::path

- No case: the path is per implementation — oplog-files tests/log_file.rs::path

## OpLogFile::read

- Read None when there is no log — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Read the appended records in order, each ending in a newline — wuji-api contract::op_log_file::appends_read_back_in_order
- Keep a torn line as it was and start the next append on a line of its own — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line

## OpLogFile::read_back

- Visit no line when there is no log — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Visit each line without its newline, newest first, until visit answers false — wuji-api contract::op_log_file::read_back_is_newest_first_and_stops_on_false

## OpLogFile::append

- Add one record line with its newline, making the log when absent — wuji-api contract::op_log_file::appends_read_back_in_order
- Start on a line of its own after a torn tail — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line

## LockFiles::path

- No case: the path is per implementation — oplog-files tests/lock_files.rs::path

## LockFiles::publish

- Make a name readable with its text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Answer false for a name already there and leave its text — wuji-api contract::lock_files::second_publish_is_false_and_keeps_the_text

## LockFiles::read

- Read a published name's text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Read None for an absent name — wuji-api contract::lock_files::read_of_an_absent_name_is_none

## LockFiles::remove

- Answer true for a name there, then false — wuji-api contract::lock_files::remove_is_true_then_false

## LockFiles::list

- List exactly the names published and not removed, sorted — wuji-api contract::lock_files::list_is_sorted_published_names_not_removed

## PidProbe::pid_alive

- Answer alive for the store's own pid — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state

## PidProbe::pid_state

- Answer Alive for the store's own pid, agreeing with pid_alive — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state

## ThisProcess::pid

- Answer the same pid on every call — wuji-api contract::this_process::pid_is_the_same_on_every_call

## ThisProcess::host_name

- Answer one word with no whitespace or control character — wuji-api contract::this_process::host_name_is_one_clean_word

## Clock::unix_nanos

- Read nanoseconds since the epoch: past 2020-01-01, never back, and forward by at least a sleep — wuji-api contract::clock::unix_nanos_never_goes_back

## Clock::monotonic

- Advance by at least what sleep was asked — wuji-api contract::clock::monotonic_advances_by_at_least_the_sleep

## Clock::sleep

- Let at least the time asked pass on the monotonic clock — wuji-api contract::clock::monotonic_advances_by_at_least_the_sleep
- Let at least the time asked pass on the wall clock — wuji-api contract::clock::unix_nanos_never_goes_back

## Entropy::fill

- Give different bytes on two fills of 16 bytes — wuji-api contract::entropy::two_fills_differ

## LogOwner::log

- Give one log bound to a fresh store and repository — wuji-api contract::log_ops (every case)

## contract_cases!(log_ops, factory, git, hold)

- `git` gives the repository whose refs the log moves — wuji-api contract::log_ops::{apply_moves_its_refs_and_reads_back_done, same_key_again_answers_repeated, stale_old_value_moves_nothing, values_read_back_with_their_record, protected_ref_moved_backward_is_refused, remote_intent_is_open_then_closed_then_repeated, undo_puts_the_moved_ref_back, restore_puts_refs_back_to_an_ops_values, ref_value_is_its_id_or_none, no_old_refs_moves_nothing}
- `hold` holds the named lock as another holder with the given key — wuji-api contract::log_ops::{held_lock_answers_its_holder, with_lock_names_the_holder, live_lock_is_not_cleared}

## LogOps::apply

- Move the refs and answer Done with the operation's key and moves — wuji-api contract::log_ops::apply_moves_its_refs_and_reads_back_done
- Record and read back Done without moving a ref when there are no moves — wuji-api contract::log_ops::apply_with_no_moves_logs_and_reads_back_done
- Answer Repeated with the first Done record for the same key — wuji-api contract::log_ops::same_key_again_answers_repeated
- Answer Failed with the stale ref and actual value, moving nothing — wuji-api contract::log_ops::stale_old_value_moves_nothing

## LogOps::apply_with_values

- Store the pairs in order with the operation's record — wuji-api contract::log_ops::values_read_back_with_their_record

## LogOps::apply_protected

- Refuse a backward move of a protected ref and leave it unchanged — wuji-api contract::log_ops::protected_ref_moved_backward_is_refused

## LogOps::apply_protected_with_values

- No case: the suite lists none (SPEC-api)

## LogOps::apply_protected_with_step

- No case: the suite lists none (SPEC-api)

## LogOps::recover

- No case: the suite lists none (SPEC-api)

## LogOps::with_lock_waiting

- Run the work under a free lock, return its value and release the lock — wuji-api contract::log_ops::free_lock_runs_the_work_and_is_free_after
- Name the holder without running the work when the lock is held and the wait is zero — wuji-api contract::log_ops::held_lock_answers_its_holder

## LogOps::with_lock_notifying

- No case: the suite lists none (SPEC-api)

## LogOps::open_intent

- Answer None for an unknown operation id — wuji-api contract::log_ops::unknown_op_id_has_no_open_intent

## LogOps::read_op_log

- Read the Done record last after a successful apply — wuji-api contract::log_ops::apply_moves_its_refs_and_reads_back_done

## LogOps::read_valued_log

- Read back the record with its pairs in order — wuji-api contract::log_ops::values_read_back_with_their_record

## LogOps::new_op_id

- Give different operation ids on two calls — wuji-api contract::log_ops::two_op_ids_and_two_change_ids_differ

## LogOps::new_change_id

- Give different change ids on two calls — wuji-api contract::log_ops::two_op_ids_and_two_change_ids_differ

## LogOps::unix_now

- No case: the suite lists none (SPEC-api)

## LogOps::pids

- No case: the suite lists none (SPEC-api)

## LogOps::with_lock

- Run the work under a free lock and return its value, releasing the lock so a second call on it runs too — wuji-api contract::log_ops::with_lock_runs_work_and_releases_the_lock
- Answer Lock(Held) naming the holder without running the work when another holder has the lock — wuji-api contract::log_ops::with_lock_names_the_holder

## LogOps::open_remote_intent

- Answer Opened for a new operation, AlreadyOpen while its intent is open, and Repeated once it is closed done — wuji-api contract::log_ops::remote_intent_is_open_then_closed_then_repeated

## LogOps::close_intent

- Close an open remote intent as done, so its last record reads Done — wuji-api contract::log_ops::remote_intent_is_open_then_closed_then_repeated

## LogOps::read_marked_log

- Read the operation's closing record last for it, with phase Done — wuji-api contract::log_ops::remote_intent_is_open_then_closed_then_repeated

## LogOps::host_name

- Answer a host name that is not empty — wuji-api contract::log_ops::host_name_is_not_empty

## LogOps::undo

- Put the ref the last operation moved back to its old value, and record a Done `undo` operation with the caller's key, actor and reason — wuji-api contract::log_ops::undo_puts_the_moved_ref_back

## LogOps::restore

- Put each named ref back to its value as of the given operation, removing one that did not exist then, and record a Done `restore` operation — wuji-api contract::log_ops::restore_puts_refs_back_to_an_ops_values

## LogOps::check_restore_ref_names

- Accept a full ref name, and answer BadMove naming the first name that does not start with `refs/` — wuji-api contract::log_ops::restore_ref_names_must_be_full

## LogOps::read_ref_value

- Answer the ref's id, and None for an absent ref — wuji-api contract::log_ops::ref_value_is_its_id_or_none

## LogOps::move_old_refs

- Answer None, move no ref and record nothing when there are no old refs — wuji-api contract::log_ops::no_old_refs_moves_nothing
- Move each ref under the old prefixes to its new name, leave the old names absent, and record a Done rename-refs operation by the actor — wuji-api contract::log_ops::move_old_refs_moves_its_refs

## LogOps::lock_path

- Answer a path whose file name is the lock's file name, and BadName for an invalid lock name — wuji-api contract::log_ops::lock_path_names_the_lock_file

## LogOps::clear_dead_locks

- Answer an empty list when no lock is held — wuji-api contract::log_ops::no_locks_clear_to_an_empty_list
- Answer Held naming a live holder and leave its lock held, and skip a lock the caller names as held — wuji-api contract::log_ops::live_lock_is_not_cleared

## FileSystemOwner::file_system

- Give a fresh file system for the case — wuji-api contract::file_system (every case)

## FileSystemOwner::root

- Give the case's empty root folder — wuji-api contract::file_system (every case)

## FileSystemOwner::make_link

- Make a link to the given target — wuji-api contract::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Make a link to a folder that path resolution follows — wuji-api contract::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail

## FileSystemOwner::clones

- Say whether the owner's file system clones a build dir on this platform — wuji-api contract::file_system::clone_tree_target_holds_the_source_files

## FileSystemOwner::set_mtime

- Set a file's modified time to the given unix seconds — wuji-api contract::file_system::measure_tree_newest_is_the_newest_entry
- Given a link, follow it and set its target's time — wuji-api contract::file_system::set_mtime_through_a_link_stamps_the_target

## FileSystemOwner::make_unreadable

- Make the folder's listing refused, and answer false when the owner cannot on this OS, or runs as root (the real owner can still list the folder) — wuji-api contract::file_system::measure_tree_names_an_unreadable_entry

## FileSystem::read

- Follow a link to a file and read its bytes — wuji-api contract::file_system::read_follows_a_link_to_a_file
- Read the whole file's bytes — wuji-api contract::file_system::write_whole_then_read_gives_the_bytes_back
- Answer None for a missing file — wuji-api contract::file_system::read_list_and_entry_of_nothing_answer_none
- Refuse a file inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::read_beneath_a_marked_folder_is_refused

## FileSystem::write_whole

- Replace a link with a file without changing the target — wuji-api contract::file_system::a_removed_or_overwritten_link_no_longer_shows
- Make missing parents and replace the whole file on a second write — wuji-api contract::file_system::write_whole_then_read_gives_the_bytes_back
- Refuse a file inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused

## FileSystem::write_whole_executable

- Write a file that runnable then answers true for — wuji-api contract::file_system::executable_file_is_runnable

## FileSystem::write_link

- Make a link at the path naming the target, making missing parents; entry reports the link without following it — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there
- Replace a file or a link already at the path — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there
- Refuse a folder at the path with IsADirectory, leaving the folder and what it holds — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [over a folder]
- Refuse a link inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused
- On Windows, turn each / of the target into \ — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [missing parent]
- On Windows, refuse a non-UTF-8 target with InvalidData, leaving the path as it was — wuji-api contract::file_system::write_link_makes_a_link_replacing_what_was_there [non-UTF-8 target]

## FileSystem::runnable

- Answer true for a file written executable — wuji-api contract::file_system::executable_file_is_runnable
- Answer false for a missing path, a folder and a broken link — wuji-api contract::file_system::missing_folder_and_broken_link_are_not_runnable
- Answer false for an ordinary file on unix and true elsewhere — wuji-api contract::file_system::ordinary_file_runnable_depends_on_platform

## FileSystem::append_line

- Append a newline-terminated line of its own after a torn tail or in a new file — wuji-api contract::file_system::append_line_after_a_torn_tail_starts_its_own_line
- Refuse a file inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused

## FileSystem::remove_file

- Remove the link and leave its target intact — wuji-api contract::file_system::a_removed_or_overwritten_link_no_longer_shows
- Answer true for a file there, then false — wuji-api contract::file_system::remove_file_and_remove_tree_answer_true_then_false

## FileSystem::rename

- Move a folder with its contents to the new path — wuji-api contract::file_system::rename_moves_a_folder_with_its_contents
- Move the link itself without changing its target — wuji-api contract::file_system::a_removed_or_overwritten_link_no_longer_shows
- Move the file and its bytes to the new path — wuji-api contract::file_system::rename_moves_a_file
- Refuse moving a folder whose listing is refused to another parent with PermissionDenied, leaving it in place — wuji-api contract::file_system::rename_of_an_unreadable_folder_to_another_parent_is_refused
- On macOS, refuse moving a folder over an empty folder whose listing is refused with PermissionDenied, leaving the source in place and the destination still refused — wuji-api contract::file_system::rename_over_an_unreadable_empty_folder_is_refused
- Refuse a move into a folder whose listing is refused with PermissionDenied, leaving the source — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused
- Refuse moving an entry out of a folder whose listing is refused with PermissionDenied, leaving nothing at the destination — wuji-api contract::file_system::rename_out_of_an_unreadable_folder_is_refused
- Move a folder whose listing is refused within its parent; the old path can then be made again and measured — wuji-api contract::file_system::rename_of_an_unreadable_folder_in_its_parent_then_make_it_again

## FileSystem::create_dir_all

- Make a folder at the given path — wuji-api contract::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Refuse a new folder inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused
- Refuse a new folder made through a link into a folder whose listing is refused with PermissionDenied, leaving the link — wuji-api contract::file_system::create_dir_all_through_a_link_into_an_unreadable_folder_is_refused
- Refuse a folder already there inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::create_dir_all_of_an_existing_child_under_a_marked_folder_is_refused

## FileSystem::list

- Follow a link to a folder and list its sorted names — wuji-api contract::file_system::list_follows_a_link_to_a_folder
- List an empty folder after its last file goes — wuji-api contract::file_system::list_of_a_folder_after_its_last_file_goes_is_empty
- List the folder's names in sorted order — wuji-api contract::file_system::list_is_sorted
- Answer None for a missing folder — wuji-api contract::file_system::read_list_and_entry_of_nothing_answer_none
- Refuse a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::remove_tree_of_an_unreadable_folder_keeps_it

## FileSystem::entry

- Distinguish file, folder and link and give the link target without following it — wuji-api contract::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Answer None for an absent path — wuji-api contract::file_system::read_list_and_entry_of_nothing_answer_none
- Answer Folder for a folder whose listing is refused — wuji-api contract::file_system::remove_tree_of_an_unreadable_folder_keeps_it
- Refuse an entry inside a folder whose listing is refused with PermissionDenied; the folder itself still answers Folder — wuji-api contract::file_system::entry_beneath_a_marked_folder_is_refused

## FileSystem::remove_tree

- Remove only the link when the path is a link — wuji-api contract::file_system::a_removed_or_overwritten_link_no_longer_shows
- Remove the folder and its contents, answering true then false — wuji-api contract::file_system::remove_file_and_remove_tree_answer_true_then_false
- Refuse a folder whose listing is refused, or a folder holding one, with PermissionDenied, and keep the refused folder listed in its parent; entry still answers Folder for it, and listing it and measuring the tree both return PermissionDenied — wuji-api contract::file_system::remove_tree_of_an_unreadable_folder_keeps_it

## FileSystem::clone_tree

- From an owner that clones, answer Shared or Copied naming the build dir and preserve the bytes of its direct and nested files — wuji-api contract::file_system::clone_tree_target_holds_the_source_files
- From an owner that cannot clone, answer Refused naming the build dir and leave none of those files in the target — wuji-api contract::file_system::clone_tree_target_holds_the_source_files
- After a successful clone, answer Kept naming the build dir on a second clone into the same folder — wuji-api contract::file_system::clone_tree_target_holds_the_source_files
- Answer Absent naming a build dir missing from the parent — wuji-api contract::file_system::clone_tree_target_holds_the_source_files
- Answer Refused naming the build dir when the parent's build dir is a folder whose listing is refused, leaving nothing in the target — wuji-api contract::file_system::clone_tree_of_an_unreadable_source_is_refused
- Answer Absent naming the build dir when a folder above the parent's build dir has its listing refused, leaving nothing in the target — wuji-api contract::file_system::clone_tree_of_a_source_under_an_unreadable_parent_is_absent
- Answer Refused, never Kept, when the target's folder root, holder or an ancestor of the holder has its listing refused, even with the target already there: could not open <folder> for the folder root, clonefile refused for the holder, could not make <holder> for an ancestor, each with the denial text — wuji-api contract::file_system::clone_tree_into_a_marked_destination_is_refused_never_kept
- Answer Absent naming the build dir when its linked ancestor sits inside a folder whose listing is refused, leaving nothing in the target — wuji-api contract::file_system::clone_tree_through_a_linked_ancestor_beneath_a_marked_folder_is_absent

## FileSystem::measure_tree

- Count the bytes written outside skipped folders — wuji-api contract::file_system::measure_tree_counts_what_was_written
- Count a link's target text without following it, alone or in a folder — wuji-api contract::file_system::measure_tree_counts_a_link_as_its_target_text
- An absent path has zero bytes and no newest time — wuji-api contract::file_system::measure_tree_newest_is_the_newest_entry
- An empty folder has no newest time — wuji-api contract::file_system::measure_tree_newest_is_the_newest_entry
- A folder of files reports the later of two modification times set after the present, whatever order the files were written in — wuji-api contract::file_system::measure_tree_newest_is_the_newest_entry
- An entry below the path whose listing is refused answers that kind, with its own path at the start of the text; a readable tree still measures — wuji-api contract::file_system::measure_tree_names_an_unreadable_entry
- A path inside a folder whose listing is refused answers PermissionDenied, with the path at the start of the text — wuji-api contract::file_system::measure_tree_beneath_a_marked_folder_is_refused

## FileSystem::free_bytes

- Answer InvalidInput for a path holding a NUL — wuji-api contract::file_system::free_bytes_rejects_a_nul_path

## FileSystem::volume_of

- No case: comparing two volumes is real-only (SPEC-api)

## FileSystem::realpath_forgiving

- Follow a link in the existing prefix — wuji-api contract::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail
- Keep a missing tail — wuji-api contract::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail
- Resolve `..` in the existing prefix through the file system — wuji-api contract::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail
- Stop at a folder whose listing is refused and keep the rest as written, without following a link inside it — wuji-api contract::file_system::realpath_forgiving_beneath_a_marked_folder_answers_the_mark_then_the_tail

## FileSystem::write_new

- Write the given bytes at a new path — wuji-api contract::file_system::write_new_creates_once_and_keeps_the_first_bytes
- Answer AlreadyExists at an existing path and keep the first bytes — wuji-api contract::file_system::write_new_creates_once_and_keeps_the_first_bytes
- Refuse a file inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused

## FileSystem::write_whole_synced

- Make missing parents and write the given bytes — wuji-api contract::file_system::write_whole_synced_replaces_the_whole_file
- Replace the whole file on a second write — wuji-api contract::file_system::write_whole_synced_replaces_the_whole_file

## FileSystem::create_dir

- Make one folder level — wuji-api contract::file_system::create_dir_makes_one_new_level
- Answer NotFound when the parent is missing — wuji-api contract::file_system::create_dir_makes_one_new_level
- Answer AlreadyExists when the path is taken — wuji-api contract::file_system::create_dir_makes_one_new_level
- Refuse a folder inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::making_inside_an_unreadable_folder_is_refused
- Make a folder again at the path a refused folder was renamed from — wuji-api contract::file_system::rename_of_an_unreadable_folder_in_its_parent_then_make_it_again

## FileSystem::remove_dir

- Refuse a non-empty folder and keep its contents — wuji-api contract::file_system::remove_dir_removes_only_an_empty_folder
- Remove an empty folder and leave its parent — wuji-api contract::file_system::remove_dir_removes_only_an_empty_folder
- Refuse a missing folder — wuji-api contract::file_system::remove_dir_removes_only_an_empty_folder
- Remove an empty folder whose listing is refused; the folder can then be made again and measured — wuji-api contract::file_system::remove_dir_of_an_unreadable_empty_folder_then_make_it_again

## FileSystem::canonicalize

- Resolve a link to the canonical path of its target — wuji-api contract::file_system::canonicalize_resolves_a_link_and_refuses_a_missing_part
- Answer NotFound when a path component is missing — wuji-api contract::file_system::canonicalize_resolves_a_link_and_refuses_a_missing_part
- Refuse a path inside a folder whose listing is refused with PermissionDenied — wuji-api contract::file_system::canonicalize_beneath_a_marked_folder_is_refused

## RunnerOwner::runner

- Give the case's program runner — wuji-api contract::runner (every case)

## RunnerOwner::folder

- Give the working folder for the program — wuji-api contract::runner (every case)

## RunnerOwner::exits_with

- Give a program and arguments for the requested exit code and stderr — wuji-api contract::runner::exit_code_and_output_come_back

## RunnerOwner::runs_past

- Give a program and arguments that outlast the limit — wuji-api contract::runner::past_its_limit_is_ended_as_a_timeout

## Runner::run

- Return the program's exit code and stderr — wuji-api contract::runner::exit_code_and_output_come_back
- End an over-limit program and answer TimedOut with the limit — wuji-api contract::runner::past_its_limit_is_ended_as_a_timeout

## RunnerOwner::sleeps_then_marks

- Give a program and arguments that sleep for the requested seconds before creating the marker — wuji-api contract::runner::start_detached_returns_before_the_program_ends

## RunnerOwner::exits_with_input

- Give a program and arguments that take the exit code from the first line of stdin — wuji-api contract::runner::run_attached_passes_input_and_returns_the_code

## RunnerOwner::ends_by_signal

- On Unix give a program and arguments that end the program by the requested signal — wuji-api contract::runner::run_attached_returns_the_signal

## Runner::start_detached

- Return success before the sleeping program creates its marker — wuji-api contract::runner::start_detached_returns_before_the_program_ends

## Runner::run_attached

- Pass the given bytes to stdin and return the program's exit code — wuji-api contract::runner::run_attached_passes_input_and_returns_the_code
- On Unix return the signal that ended the program — wuji-api contract::runner::run_attached_returns_the_signal

## JoinOwner::join

- Give one JoinOps bound to a fresh repository — wuji-api contract::join_ops (every case)

## contract_cases!(join_ops, factory, git)

- `git` gives the repository the join replays in — wuji-api contract::join_ops::{replay_mapped_refuses_a_missing_tip, replay_mapped_by_id_refuses_a_missing_tip, replay_mapped_empty_range_is_clean, replay_mapped_by_id_empty_range_is_clean}

## JoinOps::replay_mapped

- Refuse an onto commit that does not exist with OntoMissing before looking up the tip — wuji-api contract::join_ops::replay_mapped_checks_onto_before_tip
- Refuse a tip ref that does not exist with TipMissing naming the ref — wuji-api contract::join_ops::replay_mapped_refuses_a_missing_tip
- Answer Clean at onto with no mapped commits and nothing settled for an empty range — wuji-api contract::join_ops::replay_mapped_empty_range_is_clean

## JoinOps::replay_mapped_by_id

- Refuse an onto commit that does not exist with OntoMissing before looking up the tip — wuji-api contract::join_ops::replay_mapped_by_id_checks_onto_before_tip
- Refuse a tip that does not exist with TipMissing naming its id — wuji-api contract::join_ops::replay_mapped_by_id_refuses_a_missing_tip
- Answer Clean at onto with no mapped commits and nothing settled for an empty range — wuji-api contract::join_ops::replay_mapped_by_id_empty_range_is_clean

## JoinOps::settle_receipts

- Return a clean answer unchanged with nothing settled — wuji-api contract::join_ops::clean_receipts_are_unchanged

## JoinOps::replay_mapped_continued

- No case: real only, never a case (SPEC-api, join_ops); join — src/replay_mapped_continued_settling_tests.rs::conflicted_merge_commit_is_rejected

## JoinOps::resolved_commit_of

- No case: real only, never a case (SPEC-api, join_ops); join — src/resolved_commit_of_tests.rs::commit_read_and_write_failures_are_git_errors

## JoinOps::continue_line

- No case: answered from the test set (SPEC-api, join_ops); join's continue_line tests

## JoinOps::replay_range_start_with_origin

- No case: real only, never a case (SPEC-api, join_ops); join — src/replay_range_start_with_origin_tests.rs::{replay_range_start_with_origin_returns_none_for_an_unrelated_zone, replay_range_start_with_origin_keeps_the_start_for_an_unrelated_origin, replay_range_start_with_origin_propagates_an_ancestry_failure}

## JoinOps::read_marked_files

- No case: the stand-in answers it only from what the test set (SPEC-api, join_ops); join — src/read_marked_files_tests.rs::a_link_to_a_directory_reports_a_file_read_error

## JoinOps::write_conflicted_files

- No case: the stand-in answers it only from what the test set (SPEC-api, join_ops); join — src/write_conflicted_files_tests.rs::blob_write_failure_is_a_git_error

## JoinOps::absorb

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures

## JoinOps::absorb_checkout

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops; SPEC-checkouts "absorb"); join — tests/absorb/main.rs::absorb_checkout_folds_own_lines_and_leaves_lines_the_parent_holds

## JoinOps::check_restore_join_state

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/check_restore_join_state_tests.rs::missing_git_directory_is_a_git_error

## JoinOps::join_on_base_with_origin

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows

## JoinOps::join_checkout

- No case: JoinMemory answers it only from what the test set (SPEC-api, ADR 0165); join — src/join_checkout_settling_tests.rs::join_checkout_rows

## JoinOps::make_partner_merge

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases

## JoinOps::overlap

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/pair_overlaps_tests.rs::no_requests_give_no_pairs

## JoinOps::overlap_for

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/overlap_for_tests.rs::failed_lookup_for_an_unselected_request_is_reported

## JoinOps::cut_partner_side

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/cut_partner_side_tests.rs::cut_partner_side_answers_none_for_invalid_and_unknown_pins

## JoinOps::partner_side

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/partner_side_tests.rs::partner_side_names_a_missing_zone

## JoinOps::paused_join

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — tests/paused_join.rs::no_state_file_answers_none

## JoinOps::put_back_resolutions

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance

## JoinOps::release_partners

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/release_partners_settling_tests.rs::release_partners_errors

## JoinOps::resolve_on_base

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/resolve_on_base_settling_tests.rs::resolve_reports_ref_read_and_post_move_cleanup_failures

## JoinOps::restore_join_state

- No case: JoinMemory answers it only from what the test set (SPEC-api, join_ops wave 5); join — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures

## SnapshotOwner::snapshot

- Give one SnapshotOps bound to a fresh repository — wuji-api contract::snapshot_ops (every case)

## contract_cases!(snapshot_ops, factory, git)

- `git` gives the repository whose commit commit_paths takes as parent — wuji-api contract::snapshot_ops::no_paths_are_the_same

## SnapshotOps::commit_paths

- Refuse an absolute path with Paths(Absolute) naming it, before reading the parent — wuji-api contract::snapshot_ops::absolute_path_is_refused_before_reading
- Refuse a path with a `..` part with Paths(ParentPart) naming it, before reading the parent — wuji-api contract::snapshot_ops::parent_part_is_refused_before_reading
- Answer Same for no paths — wuji-api contract::snapshot_ops::no_paths_are_the_same

## FoldersOwner::folders

- Give one FoldersOps bound to a fresh repository — wuji-api contract::folders_ops (every case)

## FoldersOps::drop_attempts_set_aside

- Refuse a bad zone name with Plan naming it, before reading the repository — wuji-api contract::folders_ops::drop_attempts_refuses_a_bad_zone_name

## FoldersOps::keep_set_aside

- Refuse a bad request name with Plan naming it, before reading the repository — wuji-api contract::folders_ops::keep_refuses_a_bad_request_name
- Refuse attempt number 0 with Plan, before reading the repository — wuji-api contract::folders_ops::keep_refuses_attempt_zero

## FoldersOps::make_checkout_folder_waiting

- No case: the folders suite has no checkout case yet (SPEC-checkouts); folders — the ZIT a checkout made on a throwaway repository is sparse to its paths and on its branch (SPEC-checkouts Tests)

## FoldersOps::read_checkout_record

- No case: the folders suite has no checkout case yet (SPEC-checkouts); folders — the ZUT of the record's encode and decode for a checkout (SPEC-checkouts Tests)

## FoldersOps::rewrite_checkout_base

- No case: the folders suite has no checkout case yet (SPEC-checkouts, ADR 0165); folders — the ZUT that rewrite_checkout_base writes the new base into a checkout's record and answers the record (SPEC-checkouts 'join in a checkout')

## FoldersOps::need_checkout_waiting

- No case: the folders suite has no checkout case yet (SPEC-checkouts, ADR 0167); folders — the ZUT that need_checkout_waiting appends the paths to a checkout's record paths and answers the record, writing no need line (SPEC-checkouts 'The agent verbs in a checkout')

## FoldersOps::widen_waiting

- Refuse a path with a `..` part with Plan naming it, before reading the folder — wuji-api contract::folders_ops::widen_refuses_a_path_outside_the_folder

## FolderRecordsOwner::seeded

- Give one FolderRecords over a fresh folder holding the seeded record, with that folder and its git dir — wuji-api contract::folder_records (every case)

## FolderRecords::read_recorded_base

- Answer None with no record and for a checkout record, the record's base with no partners for a request record, and Record for a record that does not decode, naming a path under the git dir and a reason — wuji-api contract::folder_records::read_recorded_base_answers_the_folder_record

## FolderRecords::read_checkout_record

- Answer None with no record and for a folder record, and the checkout record for a checkout — wuji-api contract::folder_records::read_checkout_record_answers_the_checkout_record

## FolderRecords::rewrite_request_base

- Answer a request record with the new base; refuse a zone folder with ZoneFolder, an attempt with AttemptFolder, a checkout with CheckoutFolder and a folder with no record with NotAFolder, each naming the folder; read before and after, read_recorded_base answers the seeded base then the new base for a request record, and the same answer twice after every refusal — wuji-api contract::folder_records::rewrite_request_base_rewrites_a_request_record_only
- Refuse a partner whose zone or request name the branch rules refuse with Plan naming it, before reading the record, so an attempt answers Plan, not AttemptFolder; read before and after, read_recorded_base answers the seeded base both times — wuji-api contract::folder_records::rewrite_request_base_refuses_a_bad_partner_first

## FolderRecords::rewrite_checkout_base

- Answer a checkout record with the new base; refuse a folder record with DifferentFolder carrying it and a folder with no record with NotAFolder, each naming the folder; read before and after, read_checkout_record answers the seeded checkout record then it with the new base for a checkout record, and the same answer twice after every refusal — wuji-api contract::folder_records::rewrite_checkout_base_rewrites_a_checkout_record_only

## LandOwner::land

- Give one LandOps bound to a fresh repository — wuji-api contract::land_ops (every case)

## LandOps::record_evidence

- Refuse a name that is empty, over 40 characters, or holds a character other than a lowercase ASCII letter, a digit or `-`, with BadName naming it, before reading the commit — wuji-api contract::land_ops::record_evidence_refuses_a_bad_name
- Refuse a detail holding a line feed or carriage return with BadDetail naming it, before reading the commit — wuji-api contract::land_ops::record_evidence_refuses_a_bad_detail
- Check the name before the detail — wuji-api contract::land_ops::record_evidence_checks_the_name_before_the_detail

## LandOps::push_branch

- No case: one call of land's push_branch, proved by land tests/push_branch_zit/push_cases.rs and tests/push_branch_zit/checkpoint_cases.rs; land-memory's answer is proved by src/impl_land_ops_tests.rs::answered_from_what_the_test_set

## LandOps::restore_backup

- Refuse a host that is empty or holds a `/` with BadHost naming it, before reading the remote — wuji-api contract::land_ops::restore_backup_refuses_a_bad_host

## LandOps::promote

- Refuse a branch that is not exactly one of the protected names with NotProtected naming it, before reading the commit — wuji-api contract::land_ops::promote_refuses_an_unprotected_branch

## read_ref_value

- Answer the id of a held name — src/read_ref_value_tests.rs::read_ref_value["held name"]
- Answer None for an absent name — src/read_ref_value_tests.rs::read_ref_value["absent name"]
- Preserve a read error in OplogError::Git — src/read_ref_value_tests.rs::read_ref_value["read error"]

## check_restore_ref_names

- Accept a full name whose format check passes — src/check_restore_ref_names_tests.rs::check_restore_ref_names["full name"]
- Report BadMove naming a short name before checking any formats — src/check_restore_ref_names_tests.rs::check_restore_ref_names["short name"]
- Report BadMove for a name containing NUL before checking its format — src/check_restore_ref_names_tests.rs::check_restore_ref_names["NUL in name"]
- Report BadMove when the format check returns false — src/check_restore_ref_names_tests.rs::check_restore_ref_names["format refused"]
- Preserve a format check error in OplogError::Git — src/check_restore_ref_names_tests.rs::check_restore_ref_names["format error"]
- Report BadMove naming an empty name before checking any formats — src/check_restore_ref_names_tests.rs::check_restore_ref_names["empty name"]

## list_old_refs

- List the refs under the old prefix, then those under the old backup prefix, in that order — src/list_old_refs_tests.rs::list_old_refs["both prefixes"]
- Refuse with the listing's own error, unchanged, when a listing fails — src/list_old_refs_tests.rs::list_old_refs["listing error"]
