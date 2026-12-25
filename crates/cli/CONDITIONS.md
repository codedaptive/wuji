## the dependency check

- A workspace package missing from kinds.txt fails, naming it — tests/layers/main.rs::check_names_each_breach[missing_kind]
- A kinds.txt line naming no package fails, naming it — tests/layers/main.rs::check_names_each_breach[kind_names_no_package]
- A kinds.txt line with an unknown kind fails, naming it — tests/layers/main.rs::check_names_each_breach[unknown_kind]
- A forbidden dependency missing from allowlist.txt fails, naming it — tests/layers/main.rs::check_names_each_breach[forbidden_not_allowed]
- An allowlist line that is no longer a dependency fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_not_a_dependency]
- An allowlist line now allowed by the table fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_now_allowed]
- A package named on more than one kinds.txt line fails, naming it — tests/layers/main.rs::check_names_each_breach[kind_named_twice]
- An allowlist.txt line out of sorted order fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_unsorted]
- A clean graph with matching files passes — tests/layers/main.rs::check_names_each_breach[clean]
- The workspace itself keeps the table — tests/layers/main.rs::workspace_keeps_the_table

## absorb

- Fold two hunks of one file into the two commits that own them — tests/save_join_runs/absorb.rs::absorb_folds_two_hunks_of_one_file_into_their_owners
- Keep an executable file's 100755 mode in the commit it folds into — tests/save_join_runs/absorb.rs::absorb_preserves_executable_mode
- Propagate a Git failure during verification without moving the request ref or logging an absorb record — tests/save_join_runs/absorb.rs::absorb_propagates_verification_git_failure_without_moving_or_logging
- Leave all hunks of a commit emptied by replay and retry the rest — unreachable (absorb_rewrite.rs:34, reached only when replay_commit.rs:42 finds wuji_types::dropped_as_emptied (crates/wuji-types/src/dropped_as_emptied.rs:9) true for a later commit that owns hunks): a hunk's home is the own commit that last made every line it touches, so no later commit changed the lines an earlier hunk folds; the running tip differs from the later commit's parent only at those lines, so replaying a later commit whose tree differs from its parent still carries its own change and never comes out as the running tip's tree, and where the changes adjoin the merge conflicts instead (absorb_rewrite.rs:35)
- Skip a non-empty commit with no hunks that replay drops as emptied (absorb_rewrite.rs:33, replay_commit.rs:42, crates/wuji-types/src/dropped_as_emptied.rs:9) — unreachable: the same reason as the row above, since it holds for every later commit, with or without hunks
- Leave the nearest earlier owner's hunks when no earlier hunk matches the replay conflict paths — unreachable: the running tree differs from the replayed commit's parent only at the paths of the earlier hunks, and Git reports a conflict only at a path both sides changed, so an earlier hunk always matches
- Leave all the owner's hunks when none matches the fold conflict paths — unreachable: the fold's other side is T plus the owner's hunks, so it differs from T only at their paths, and a fold conflict always names one of them

## join

- Refuse a join whose zone moved sideways without logging a join-zone-request record — tests/save_join_runs/zone_moved_sideways_tests.rs::zone_moved_sideways_reports_the_protected_join_refused
- Replay a clean range on the forced fallback to the same tree and commit messages as native replay — tests/save_join_runs/joins.rs::join_clean_replay_fallback_matches_native

## undo

- Undo the local save past a remote checkpoint of the request ref — tests/across_kits/undo_save_join_resolve/remote_mark.rs::undo_skips_a_remote_checkpoint_of_the_request_ref

## restore

- Restore the ref and its folder to their local values past a remote Done before the named operation — tests/log_restore_runs/run_restore_repeat_tests.rs::restore_preview_plans_past_a_remote_done
- Restore the ref and its folder past a remote Done with the same key — tests/log_restore_runs/run_restore_repeat_tests.rs::restore_preview_skips_a_remote_done_with_the_same_key

## resolve

- Finish, once, a resolve killed after its request ref moved, with the join-rebase intent open, without moving the ref again — tests/resolve_runs/resolve_base_tests.rs::resolve_recovers_after_rebase_ref_update_once
- Finish, once, a resolve killed with rebased_to saved and no ref moved, moving the ref to the saved commit with one intent record — tests/resolve_runs/resolve_base_tests.rs::resolve_recovers_saved_rebase_before_ref_update_once

## folder request --with <zone>@<pin>

- An abbreviated pin naming no commit is refused with exit 3 and nothing made — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_unknown_abbrev_refused
- A 4-digit pin shared by two commits on the partner zone is refused with exit 3 and nothing made — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_ambiguous_abbrev_refused
- A lower-case 8-digit pin of the partner tip records the full 40-character tip — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_known_abbrev_made
- An upper-case 8-digit pin of the partner tip records the full 40-character tip — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_known_abbrev_made

## folder refresh --with <zone>

- The cone is judged on the merge the folder moves onto: a zone path naming a nested file that is on the partner's tip, or on the zone's own tip after the folder was made, puts its parent folder in the cone, and the file's bytes land — tests/folder_runs/run_folder_refresh_with_tests.rs::adr47_refresh_with_lands_nested_partner_file

## commit-files

- Unchanged content answers Same without running a refusing pre-commit hook, nothing moved or recorded — tests/land_runs/run_commit_files_hooks_tests.rs::commit_files_hook_is_not_run_when_paths_are_same

## status

- Report a pending join folder move past a remote checkpoint of the request ref — tests/across_kits/undo_save_join_resolve/remote_mark.rs::status_finds_a_pending_join_move_past_a_remote_checkpoint
- Status skips a listed worktree gone by the time it is read, recorded or not, and still answers for the live peer's overlap — tests/status_need_runs/status_vanished_listed_tests.rs::status_skips_a_listed_folder_gone_at_its_read
- Status answers for the live peer's overlap when another listed peer folder is gone — tests/status_need_runs/status_gone_listed_tests.rs::status_reports_live_overlap_when_another_peer_folder_is_gone
- A present peer folder whose record cannot be read refuses status with exit 5 — tests/status_need_runs/status.rs::status_corrupt_peer_record_fails_instead_of_claiming_no_overlap

## after-publish

- After-publish skips a listed worktree gone by the time it is read, recorded or not, and still moves the named zone — tests/land_runs/run_after_publish_vanished_tests.rs::after_publish_skips_a_listed_folder_gone_at_its_read

## merge_toml_pairs

- Return inline merge table pairs in file order — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[1]
- Return explicit merge table pairs in file order, including nested paths — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[2]
- Refuse missing merge with the expected section name — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[3]
- Refuse a union_tables value that is not a table — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[4]
- Refuse a merge section with no union_tables key — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[5]
- Refuse extra keys in the merge section — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[6]
- Refuse an extra top-level section — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[7]
- Refuse a non-string union_tables value — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused[8]
- Refuse malformed TOML — src/config_toml/merge_toml_pairs_tests.rs::merge_toml_pairs_in_file_order_or_refused
