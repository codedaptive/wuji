# git-memory conditions

## GitMemory::new

- Start with no refs or recorded writes — git_memory_labels_tests.rs::labels

## GitMemory::fail_once

- Only the next call to the named fallible method returns the supplied error — git_memory_fail_once_tests.rs::fail_once

## GitMemory::set_version

- Make version answer the set version from every folder handle — git_memory_set_version_tests.rs::set_version

## GitMemory::labels

- Return successful labelled writes in order, excluding stale and unlabelled writes — git_memory_labels_tests.rs::labels
- Read back a successful labelled push on the sending repository — git_memory_labels_tests.rs::labels

## GitMemory::add_remote

- Register a stand-in as a remote by name — wuji-api contract::remote::fetch_ref_copies_a_ref

## GitRemote::fetch_ref

- Copy the source ref and its objects — wuji-api contract::remote::fetch_ref_copies_a_ref
- Report MissingSource for a missing remote ref — wuji-api contract::remote::fetch_ref_missing_source

## GitRemote::ls_remote

- List HEAD and all remote refs without patterns — src/impl_git_remote_tests.rs::ls_remote
- Match a pattern only at a whole tail path boundary — src/impl_git_remote_tests.rs::ls_remote
- Return an empty list for no match — src/impl_git_remote_tests.rs::ls_remote
- Report code 128 for an unknown remote — src/impl_git_remote_tests.rs::ls_remote

## GitRemote::push_labelled

- Create the remote ref with its objects — wuji-api contract::remote::push_labelled_sets_a_ref
- Report UpToDate for an unchanged ref — wuji-api contract::remote::push_labelled_up_to_date
- Refuse a stale lease and keep the remote ref — wuji-api contract::remote::push_labelled_stale_lease_is_refused
- Leave all remote refs unchanged on one atomic refusal — wuji-api contract::remote::push_labelled_atomic_one_refused_refuses_all

## GitRemote::remote_push_urls

- Return the registered remote folder — src/impl_git_remote_tests.rs::remote_push_urls
- Report code 2 for an unknown remote — src/impl_git_remote_tests.rs::remote_push_urls

## sha1

- Hash empty and nonempty input to lowercase SHA-1 hex — sha1_tests.rs::published_vectors

## GitRepo::toplevel

- Return the absolute repository root — wuji-api contract::repo::toplevel_is_the_repository_folder

## GitRepo::git_dir

- At the repository root the absolute Git directory is the shared store — wuji-api contract::repo::git_dir_of_the_top_is_the_common_dir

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

- Preserve tree, parents, author with raw date and message on a commit round trip — wuji-api contract::objects::commit_info_reads_back_commit_tree

## GitObjects::tree_of

- Peel a commit to its tree — wuji-api contract::objects::tree_of_a_commit_is_its_tree
- Return a tree ID unchanged — wuji-api contract::objects::tree_of_a_tree_is_itself
- Refuse a blob as a tree — wuji-api contract::objects::tree_of_a_blob_is_an_error

## GitObjects::tree_entry_kind

- Distinguish a file, a folder and an absent path — wuji-api contract::objects::tree_entry_kind_answers_file_folder_and_absent

## GitObjects::tree_entry_typed

- Return NotABlob for a folder — wuji-api contract::objects::tree_entry_typed_folder_is_not_a_blob

## GitObjects::tree_with_blobs

- Replace the selected file contents — wuji-api contract::objects::tree_with_blobs_replaces_contents
- Refuse a path absent from the base — wuji-api contract::objects::tree_with_blobs_refuses_a_path_the_base_lacks
- Return the base tree for no replacements — wuji-api contract::objects::tree_with_blobs_no_paths_is_the_base_tree

## GitObjects::tree_with_paths_answered

- Replace selected entries, remove selected paths missing at source and keep the rest — wuji-api contract::objects::tree_with_paths_answered_takes_paths_from_from
- Refuse overlapping paths — wuji-api contract::objects::tree_with_paths_answered_refuses_overlapping_paths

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

## GitHistory::patch_id

- Assign the same ID to the same change on different bases — wuji-api contract::history::patch_id_same_change_same_id_on_any_base
- Return None for an empty change — wuji-api contract::history::patch_id_empty_change_is_none
- Ignore line numbers and differences beyond three lines of context — src/impl_git_history_tests.rs::patch_id
- Give different context within three lines a different ID — src/impl_git_history_tests.rs::patch_id
- Ignore whitespace in changed lines — src/impl_git_history_tests.rs::patch_id
- Give a different line change a different ID — src/impl_git_history_tests.rs::patch_id
- Keep the pinned ids for swapped, repeated and mixed delete-insert changes — src/impl_git_history_tests.rs::patch_id_pinned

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

## GitHistory::replay

- Return the proposed move onto the new base without moving the ref — wuji-api contract::history::replay_onto_a_new_base
- Report a conflict without moving the ref — wuji-api contract::history::replay_conflicting_is_conflicted

## GitHistory::replay_available

- Answer true where replay runs — wuji-api contract::history::replay_onto_a_new_base
