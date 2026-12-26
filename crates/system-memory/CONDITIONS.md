# system-memory conditions

## read

- Return every byte of the file — tests/contract.rs::file_system::write_whole_then_read_gives_the_bytes_back
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- Follow a link to a file — tests/contract.rs::file_system::read_follows_a_link_to_a_file
- Follow relative link chains and return IsADirectory for a linked folder — src/read_tests.rs::read_follows_chain
- Stop a link cycle with an error — src/resolve_tests.rs::resolve_bounds_link_chains
- Refuse with PermissionDenied when a folder above the resolved path is marked, for an existing or a missing name — src/read_tests.rs::read_refuses_a_path_beneath_a_marked_folder

## write_whole

- Create parent folders and replace the bytes on a second write — tests/contract.rs::file_system::write_whole_then_read_gives_the_bytes_back
- Return NotADirectory for a file blocking a parent — src/write_whole_tests.rs::write_whole_blocked_parent
- Refuse a new file in a marked folder with PermissionDenied, with nothing changed — src/write_whole_tests.rs::write_whole_refuses_child_of_marked_folder

## append_line

- Start a new line after a torn tail and create a missing file and parent folders — tests/contract.rs::file_system::append_line_after_a_torn_tail_starts_its_own_line
- Append after an intact tail without inserting a blank line — src/append_line_tests.rs::append_line_intact_tail
- Refuse a new file in a marked folder with PermissionDenied, with nothing changed — src/append_line_tests.rs::append_line_refuses_child_of_marked_folder

## remove_file

- Return true for the first removal and false for a repeat — tests/contract.rs::file_system::remove_file_and_remove_tree_answer_true_then_false
- Remove a link without its target and refuse a folder with IsADirectory — src/remove_file_tests.rs::remove_file_link_not_folder
- Refuse removing a child of a marked folder with PermissionDenied; the file is kept — src/remove_file_tests.rs::remove_file_refuses_child_of_marked_folder

## rename

- Move a file — tests/contract.rs::file_system::rename_moves_a_file
- Return NotFound for a missing source — src/rename_tests.rs::rename_errors[/missing]
- Refuse a nonempty destination with DirectoryNotEmpty — src/rename_tests.rs::rename_errors[/src]
- Move a folder with its subtree and links — src/move_tree_tests.rs::rename_moves_subtree_including_links
- Move a listing-refused folder's mark to the new path, so the old path lists normally — src/move_tree_tests.rs::rename_carries_the_listing_mark["moves the mark"]
- Move the marks under a renamed parent to the same places under its new path — src/move_tree_tests.rs::rename_carries_the_listing_mark["parent move carries a marked child"]
- Keep the listing marks of a refused rename — src/move_tree_tests.rs::rename_carries_the_listing_mark["refused rename keeps the mark"]
- Refuse a rename over a marked empty folder with PermissionDenied (macOS; Linux unverified); the source is kept and the destination stays marked — src/move_tree_tests.rs::rename_carries_the_listing_mark["rename over a marked empty folder refused (macOS)"]
- Refuse moving a marked folder to another parent with PermissionDenied, with nothing changed and the mark kept (macOS; Linux unverified) — src/move_tree_tests.rs::rename_refuses_marked_folder_access["marked folder to another parent refused (macOS)"]
- Refuse a rename into a marked folder with PermissionDenied, with nothing changed — src/move_tree_tests.rs::rename_refuses_marked_folder_access["rename into a marked folder refused"]
- Refuse a rename out of a marked folder with PermissionDenied, with nothing changed — src/move_tree_tests.rs::rename_refuses_marked_folder_access["rename out of a marked folder refused"]
- Refuse a missing source inside a marked folder with PermissionDenied before NotFound — src/move_tree_tests.rs::rename_refuses_marked_folder_access["missing source under marked folder before NotFound"]
- Refuse a rename onto a marked non-empty folder with PermissionDenied before DirectoryNotEmpty — src/move_tree_tests.rs::rename_refuses_marked_folder_access["rename into marked nonempty folder before DirectoryNotEmpty"]

## remove_dir

- Remove an empty folder and drop the listing marks at and under it, so a folder made again there lists normally — src/remove_dir_tests.rs::remove_dir_drops_the_listing_mark["removed folder"]
- Refuse a folder that holds anything with DirectoryNotEmpty and keep its listing mark — src/remove_dir_tests.rs::remove_dir_drops_the_listing_mark["refused removal"]
- Refuse removing an empty or missing child of a marked folder with PermissionDenied before NotFound, with nothing changed — src/remove_dir_tests.rs::remove_dir_refuses_children_of_marked_folder

## create_dir

- Refuse a new or existing child of a marked folder with PermissionDenied before AlreadyExists, with nothing changed — src/create_dir_tests.rs::create_dir_refuses_child_of_marked_folder

## create_dir_all

- Create a directory that entry reports as Folder — tests/contract.rs::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Return NotADirectory when a file blocks the path — src/create_dir_all_tests.rs::create_dir_all_blocked
- Refuse a new path under a marked folder with PermissionDenied, with nothing made; the marked folder itself answers Ok — src/create_dir_all_tests.rs::create_dir_all_refuses_new_path_under_marked_folder
- Refuse with PermissionDenied when a folder above the path is marked, whether the path exists or not, and leave the tree unchanged; the marked folder itself answers Ok — src/create_dir_all_tests.rs::create_dir_all_refuses_an_existing_child_under_a_marked_folder

## write_new

- Refuse a new or existing child of a marked folder with PermissionDenied before AlreadyExists, with nothing changed — src/write_new_tests.rs::write_new_refuses_child_of_marked_folder

## write_link

- Refuse a new link in a marked folder with PermissionDenied, with nothing changed — src/write_link_tests.rs::write_link_refuses_child_of_marked_folder

## list

- Return names in sorted order — tests/contract.rs::file_system::list_is_sorted
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- List the contents of a linked folder — tests/contract.rs::file_system::list_follows_a_link_to_a_folder
- Return an empty list after removing the last file — tests/contract.rs::file_system::list_of_a_folder_after_its_last_file_goes_is_empty
- Follow a folder link and return NotADirectory for a file — src/list_tests.rs::list_link_and_file
- Answer PermissionDenied for a folder marked with refuse_listing — src/refuse_listing_tests.rs::refuse_listing["list"]

## entry

- Distinguish files, folders and links without following the final link — tests/contract.rs::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- Do not report a link after removal or replacement — tests/contract.rs::file_system::a_removed_or_overwritten_link_no_longer_shows
- Report zero length for a folder — src/entry_tests.rs::entry_lengths[/d]
- Report the length of a link's target text — src/entry_tests.rs::entry_lengths[/d/link]
- Refuse with PermissionDenied when a folder above the resolved path is marked; the marked folder itself answers Folder — src/entry_tests.rs::entry_refuses_a_path_beneath_a_marked_folder

## remove_tree

- Remove the subtree once, returning true and then false with nothing left — tests/contract.rs::file_system::remove_file_and_remove_tree_answer_true_then_false
- Remove the link without changing the target tree — src/remove_tree_tests.rs::remove_tree_leaves_target
- Answer PermissionDenied and remove nothing when the target folder is marked with refuse_listing — src/remove_tree_tests.rs::remove_tree_refuses_a_listing_refused_folder["target marked"]
- Answer PermissionDenied and remove nothing when a folder under the target is marked — src/remove_tree_tests.rs::remove_tree_refuses_a_listing_refused_folder["parent of a marked folder"]
- Answer a fail_once on RemoveTree before the mark is consulted — src/remove_tree_tests.rs::remove_tree_refuses_a_listing_refused_folder["fail_once first"]
- Drop the listing marks at and under a removed tree, including a mark on a missing path — src/remove_tree_tests.rs::remove_tree_drops_marks_under_a_removed_tree["marked missing path"]
- Refuse removing an existing or missing child path of a marked folder with PermissionDenied, with nothing removed — src/remove_tree_tests.rs::remove_tree_refuses_a_listing_refused_folder["child of a marked folder"], ["missing child of a marked folder"]

## clone_tree

- A successful clone holds the source files and a repeat returns Kept; a refusal leaves no files; a missing source returns Absent — tests/contract.rs::file_system::clone_tree_target_holds_the_source_files
- Refuse a path outside the folder — src/clone_tree_tests.rs::clone_tree_refusals[../out]
- Refuse a linked destination ancestor — src/clone_tree_tests.rs::clone_tree_refusals[folder's build/out]
- Check the source ancestor before the destination ancestor — src/clone_tree_tests.rs::clone_tree_refusals[parent's build/out]
- Refuse a linked source directory — src/clone_tree_tests.rs::clone_tree_refusals[build]
- Copy files and leave out links — src/copy_build_dir_tests.rs::clone_tree_copies_files_not_links
- Refuse a clone from a marked source with Refused, why exactly clonefile refused: Permission denied (os error 13), with nothing copied — src/clone_tree_tests.rs::clone_tree_refuses_marked_source
- Refuse a clone whose existing holder is marked with Refused, why exactly clonefile refused: Permission denied (os error 13), with nothing copied — src/clone_tree_tests.rs::clone_tree_refuses_a_marked_holder
- Refuse a clone whose holder sits under a marked folder with Refused, why could not make <holder>: Permission denied (os error 13); nothing copied, and the tree unchanged — src/clone_tree_tests.rs::clone_tree_names_a_marked_ancestor_of_its_holder
- Refuse a clone into a marked folder root with Refused, why could not open <folder>: Permission denied (os error 13); nothing copied, and the tree unchanged — src/clone_tree_tests.rs::clone_tree_names_a_marked_folder_root
- Answer Absent, with nothing copied, for a source whose parent or parent root is marked — src/clone_tree_tests.rs::clone_tree_answers_absent_for_a_source_under_a_marked_parent["marked source holder"], ["marked parent root"]
- Answer the holder refusal, not Kept, for an existing target under a marked folder — src/clone_tree_tests.rs::clone_tree_does_not_keep_a_target_under_a_mark
- Ignore a linked ancestor beneath a marked folder in the parent root and answer Absent, tree unchanged — src/clone_tree_tests.rs::clone_tree_answers_absent_for_a_linked_ancestor_under_a_marked_parent
- Ignore a linked ancestor beneath a marked folder root and refuse with could not open <folder>: Permission denied (os error 13); nothing copied, tree unchanged — src/clone_tree_tests.rs::clone_tree_names_a_marked_folder_root_past_a_link_beneath_it

## measure_tree

- Count written bytes except for skipped top-level names — tests/contract.rs::file_system::measure_tree_counts_what_was_written
- Count a link by the length of its target text — tests/contract.rs::file_system::measure_tree_counts_a_link_as_its_target_text
- Return the newest entry time, or none for a missing or empty folder — tests/contract.rs::file_system::measure_tree_newest_is_the_newest_entry
- Skip only top-level names and the root itself; count six bytes and include the newest folder time of 60 — src/measure_nodes_tests.rs::measure_tree_top_level_only["nested skip counts, top skip and root excluded"]
- Count the link text and the link's own time — src/measure_nodes_tests.rs::measure_tree_top_level_only["link itself"]
- Count a file at the root with its own time — src/measure_nodes_tests.rs::measure_tree_top_level_only["file itself"]
- Follow a link in the parent path — src/measure_nodes_tests.rs::measure_tree_top_level_only["parent link followed"]
- Return zero bytes and no time when all entries are skipped — src/measure_nodes_tests.rs::measure_tree_top_level_only["only skipped entries"]
- Return zero bytes and no time for an empty folder — src/measure_nodes_tests.rs::measure_tree_top_level_only["empty folder"]
- Return zero bytes and no time for an absent path — src/measure_nodes_tests.rs::measure_tree_top_level_only["missing"]
- Answer a failure marked on the walked folder with its kind and text prefixed by the walked path — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["folder root"]
- Answer a failure marked on a file at the walked path with its kind and text prefixed by the walked path — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["file root"]
- Answer a failure marked on a file below with its kind and text prefixed by that file's path, as the walk joins it (Path::join) — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["file below"]
- Answer PermissionDenied, its text prefixed by the walked path, for a walked folder marked with refuse_listing — src/refuse_listing_tests.rs::refuse_listing["measure_tree"]
- Answer PermissionDenied, its text prefixed by that folder's path, for a folder below marked with refuse_listing — tests/contract.rs::file_system::measure_tree_names_an_unreadable_entry
- Name the path the walk reached, as it joins it (Path::join), for a failure below a walk through a parent link — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["parent link"]
- Do not consult a failure under a skipped top-level name — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["skipped subtree"]
- Do not consult a failure under an entry that vanishes after listing — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["vanished subtree"]
- Consume no vanish_after_list mark on a failed walk — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["error preserves vanish"]
- Answer a fail_once on MeasureTree with its error unprefixed — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["whole call error"]
- Count nothing for a file below marked NotFound, still count its parent folder's time, and leave the tree unchanged — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["not found file below"]
- Count nothing for a folder below marked NotFound or for its subtree, go on to its sibling, and leave the tree unchanged — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["not found folder below"]
- Return zero bytes and no time for a walked folder marked NotFound, and leave the tree unchanged — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["not found folder root"]
- Return zero bytes and no time when the mark is on the path the walked path resolves to — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes["not found resolved root"]
- Refuse a path whose resolved root has a marked folder above it with PermissionDenied and the text "<path as given>: Permission denied (os error 13)" — src/measure_nodes_tests.rs::measure_tree_refuses_a_path_beneath_a_marked_folder

## free_bytes

- Return NotFound on a missing path — src/free_bytes_tests.rs::free_bytes_errors[/missing]
- Return InvalidInput for a NUL in the path — src/free_bytes_tests.rs::free_bytes_errors[InvalidInput]

## volume_of

- Return NotFound on a missing path — src/volume_of_tests.rs::volume_of_missing

## run

- Return the exit code and stderr — tests/contract.rs::runner::exit_code_and_output_come_back
- Return TimedOut with the supplied limit when a run exceeds it — tests/contract.rs::runner::past_its_limit_is_ended_as_a_timeout
- Return NotFound for an unset program — src/impl_runner_tests.rs::run_unset_program

## realpath_forgiving

- Resolve the existing prefix through a link and retain the missing tail — tests/contract.rs::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail
- Follow an absolute link — src/canonical_tests.rs::canonical_walks_the_existing_tree[/link/b]
- Resolve a relative link from its containing folder — src/canonical_tests.rs::canonical_walks_the_existing_tree[/a/relative/b]
- Apply .. after resolving the link — src/canonical_tests.rs::canonical_walks_the_existing_tree[/link/..]
- Return NotFound beyond the existing prefix — src/canonical_tests.rs::canonical_walks_the_existing_tree[/link/missing]
- Return NotADirectory when a file blocks the walk — src/canonical_tests.rs::canonical_walks_the_existing_tree[/a/sub/b/child]
- Bound link traversal and return an error on a cycle — src/canonical_tests.rs::canonical_walks_the_existing_tree[/loop]
- Refuse with PermissionDenied any name beneath a marked folder, checked at each component before a link is followed; the marked folder itself resolves — src/canonical_tests.rs::canonical_refuses_a_name_beneath_a_marked_folder

## new

- Start with no nodes or calls — src/new_tests.rs::new_is_empty

## Memory::default

- Share a default instance as a Send + Sync file system with no entry at a missing path — src/memory_tests.rs::default_is_shareable

## make_link

- Keep a missing target's text and read the dangling link as absent — src/make_link_tests.rs::make_link_preserves_target

## set_volume

- Use volume zero where none is set — src/set_volume_tests.rs::set_volume_nearest_folder_wins[/]
- Use the volume set on the folder — src/set_volume_tests.rs::set_volume_nearest_folder_wins[/a]
- Use the nearest ancestor's volume — src/set_volume_tests.rs::set_volume_nearest_folder_wins[/a/b/c/file]

## set_free_bytes

- Return u64::MAX for an unset volume — src/set_free_bytes_tests.rs::set_free_bytes_is_per_volume[/]
- Use the configured free space for the path's volume — src/set_free_bytes_tests.rs::set_free_bytes_is_per_volume[/a/b]

## set_answer

- Keep reusable answers per program, including stderr bytes and an absent exit code — src/set_answer_tests.rs::set_answer_is_per_program_and_reusable

## fail_once

- Return Refused for the next clone only — src/fail_once_tests.rs::fail_once_preserves_os_error_and_consumes_only_matching_method[CloneTree]
- Preserve the OS error for the next Read only; other methods do not consume it — src/fail_once_tests.rs::fail_once_preserves_os_error_and_consumes_only_matching_method[Read]
- Preserve the OS error for the next Entry only; other methods do not consume it — src/fail_once_tests.rs::fail_once_preserves_os_error_and_consumes_only_matching_method[Entry]
- Preserve the OS error for the next WriteWhole only; other methods do not consume it — src/fail_once_tests.rs::fail_once_preserves_os_error_and_consumes_only_matching_method[WriteWhole]

## fail_once_after

- Fail the first call with the given error kind when skip is 0, then let later calls succeed — src/fail_once_after_tests.rs::fail_once_after_skips_then_fails_once["skip 0"]
- Let one call through when skip is 1, fail the second with the given error kind, then let the third succeed — src/fail_once_after_tests.rs::fail_once_after_skips_then_fails_once["skip 1"]
- Do not consume the skip on a call of another method — src/fail_once_after_tests.rs::fail_once_after_skips_then_fails_once["other method first"]

## fail_entry_at

- Fail every Entry call for exactly the given path with the given kind, not only the first — src/fail_entry_at_tests.rs::fail_entry_at
- Leave Entry on other paths, including paths under it, unaffected — src/fail_entry_at_tests.rs::fail_entry_at
- Leave other methods on the path, except measure_tree, unaffected — src/fail_entry_at_tests.rs::fail_entry_at
- Fail measure_tree on the path, or on an entry it walks, with the given kind, except NotFound, which measure_tree counts as gone — src/measure_nodes_tests.rs::measure_tree_names_failed_entries_and_preserves_skips_and_vanishes

## set_mtime

- Keep the file time across an overwrite — src/set_mtime_tests.rs::set_mtime_follows_links_to_the_named_node[file]
- Change the folder's own time — src/set_mtime_tests.rs::set_mtime_follows_links_to_the_named_node[folder]
- Change the link time without touching its target — src/set_mtime_tests.rs::set_mtime_follows_links_to_the_named_node[link]
- Leave the tree unchanged for a missing path — src/set_mtime_tests.rs::set_mtime_follows_links_to_the_named_node
- Panic with set_mtime <path>: Permission denied (os error 13), the fixed macOS text on every host, when a folder above the resolved target is marked — src/set_mtime_tests.rs::set_mtime_panics_beneath_a_marked_folder

## vanish_before_remove

- Leave other paths alone and make the first removal of the marked file return false; remove a replacement normally — src/vanish_before_remove_tests.rs::vanish_before_remove_is_path_specific_and_once

## tree

- Return a snapshot independent of later changes — src/tree_tests.rs::tree_is_a_snapshot

## calls

- List calls in order, including failures — src/calls_tests.rs::calls_include_failures_in_order

## vanish_before_read

- Remove only the marked file just before read 1, returning None without affecting a replacement — src/vanish_before_read_tests.rs::vanish_before_read[nth=1]
- Remove only the marked file just before read 2, returning None without affecting a replacement — src/vanish_before_read_tests.rs::vanish_before_read[nth=2]
- Remove only the marked file just before read 4, returning None without affecting a replacement — src/vanish_before_read_tests.rs::vanish_before_read[nth=4]
- Drop the listing mark of the node the hook removes, so a folder made again there lists normally — src/read_tests.rs::vanish_before_read_drops_the_mark_of_a_vanished_folder

## vanish_after_list

- Exclude the vanished file's bytes and time — src/vanish_after_list_tests.rs::vanish_after_list["file"]
- Drop the marked subtree and continue with its sibling — src/vanish_after_list_tests.rs::vanish_after_list["folder before sibling"]
- Return zero and no time for a vanished root folder — src/vanish_after_list_tests.rs::vanish_after_list["root"]
- Match the resolved path through a parent link — src/vanish_after_list_tests.rs::vanish_after_list["resolved prefix"]
- Keep the mark on a skipped entry — src/vanish_after_list_tests.rs::vanish_after_list["skipped top"]
- Keep the mark when measuring a file directly — src/vanish_after_list_tests.rs::vanish_after_list["file root retains mark"]
- Consume the mark once and leave a replacement intact — src/vanish_after_list_tests.rs::vanish_after_list["once only"]
- Drop the listing marks at and under a folder the walk found vanished, so a folder made again there lists normally — src/measure_nodes_tests.rs::measure_tree_drops_the_mark_of_a_vanished_folder

## refuse_listing

- Refuse the folder's listing (list, measure_tree, remove_tree), and writes, renames and removals of its children and clones from it, with PermissionDenied; a mark made through a link marks the folder it reaches — src/refuse_listing_tests.rs::refuse_listing
- Leave entry on the marked folder answering Folder — src/refuse_listing_tests.rs::refuse_listing["entry"]
- Leave other folders listing normally — src/refuse_listing_tests.rs::refuse_listing["sibling list"]

## refuse_marked

- Refuse with PermissionDenied when the given path or any folder above it is a marked folder; a missing marked path or a marked file answers Ok — src/refuse_marked_tests.rs::refuse_marked_refuses_beneath_any_marked_folder

## first_marked

- Answer the outermost marked folder above a path, or None when no folder above it is marked — src/first_marked_tests.rs::first_marked_finds_the_outermost_marked_folder

## denied

- Answer every marked-folder denial with the fixed macOS text Permission denied (os error 13) on every host, never the host's decoding of error 13 — src/clone_tree_tests.rs::clone_tree_refuses_marked_source, src/set_mtime_tests.rs::set_mtime_panics_beneath_a_marked_folder
