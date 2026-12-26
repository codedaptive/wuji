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

## run_in

- Outside any git repository an agent verb, join included, drops the directory line and takes whoever ran this command and run it inside a Wuji folder — src/shell/run_in_tests.rs::outside_a_repository_an_agent_verb_takes_whoever_ran_this_command
- Outside any git repository a harness verb that reads the folder context (snapshot, commit-files, folder widen, narrow, attempts, drop, keep, release) takes the agent words, and folder new keeps the repository words — tests/log_restore_runs/run_git_floor_tests.rs::harness_verbs_outside_a_repository_take_the_agent_words_and_folder_new_the_repository_words

## push

- parse_push_args takes one short or fully qualified branch and at most one named remote, rejecting missing or extra arguments — src/push/parse_push_args_tests.rs::push_takes_one_branch_and_an_optional_remote
- push_lock locks the branch's join lock by its lock key, a slash branch included — src/push/push_lock_tests.rs::push_locks_the_branch_key
- push_report preserves the answer and orders branch, commit, remote, ref, remote_commit and reason, with absent values null — src/push/push_report_tests.rs::push_preserves_the_answer_and_orders_the_branch_fields
- run_push publishes a local branch to the selected or configured remote, handles repeat, ahead, divergence and missing branch, and leaves local refs alone — tests/save_push_runs/push.rs::push_a_local_branch[first,repeat,ahead,diverged,missing,configured-remote]
- run_push publishes a branch with a slash in its name — tests/save_push_runs/push.rs::push_a_local_branch[slash-branch]
- run_push with no remote named and none in the config, from `init --actor` alone or with no config at all, refuses exit 2 `bad-config` and pushes nothing — tests/save_push_runs/push.rs::push_a_local_branch[no-remote,no-config]
- run_push with no config and `--remote` pushes the branch — tests/save_push_runs/push.rs::push_a_local_branch[no-config-remote]
- run_push of a missing branch is exit 3 with next `name a local branch: ccwuji push <branch>` — tests/save_push_runs/push.rs::push_a_local_branch[missing]
- A branch moved by a join and then pushed is on the remote at its tip, read back, with next `nothing to do` — tests/save_push_runs/push.rs::push_a_local_branch[joined-parent]
- The upkeep group lists push after folder new with its optional remote and leased push description — src/help/help_groups_tests.rs::each_group_lists_its_verbs_in_the_spec_order, src/help/help_groups_tests.rs::push_has_the_branch_term_and_lease_line

## save-push

- Pushed without or with a kept checkpoint reports both remote and saved ids — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[pushed,pushed-kept]
- An already-held checkpoint succeeds without a push — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[already]
- A verification mismatch reports the actual remote id or nothing — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[mismatch-id,mismatch-empty]
- A diverged, deleted, or locally missing checkpoint gives its owner and next step, a request's missing-here next asking the zone's coordinator — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[diverged,deleted,missing-here]
- A remote refusal names its reason — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[remote-refused]
- An unreachable remote shows the first stderr line and retains the whole trimmed reason — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[unreachable]
- A local hook refusal lists each output line and its reason — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[local-hook]
- A failed push answers push-failed — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[failed]
- A remote already ahead answers push-failed for save-push, since its plan always keeps — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[remote-ahead]
- push answers pushed, already-pushed and remote-ahead with exit 0 and nothing to do next — src/push_answer/push_answer_for_tests.rs::push_answers_follow_the_publishing_contract[pushed,pushed-kept,already,remote-ahead]
- push answers a diverged remote with exit 3 and the forward-only next, whether or not the remote's commit is here, and a deleted remote ref with push as its next — src/push_answer/push_answer_for_tests.rs::push_answers_follow_the_publishing_contract[diverged,missing-here,deleted]
- push's other answers are save-push's without the saved-here opening, NotVerified keeping the closing `; the commit is saved here`, each next naming ccwuji push and the branch — src/push_answer/push_answer_for_tests.rs::push_answers_follow_the_publishing_contract[mismatch-id,mismatch-empty,remote-refused,unreachable,local-hook,failed]
- A request's push plan keeps under its checkpoint prefix — src/save_push/save_push_plan_tests.rs::save_push_plan_names_the_kept_prefix_or_refuses_the_ref[request]
- A request folder's ref that is not a request branch is refused as failed, naming the ref — src/save_push/save_push_plan_tests.rs::save_push_plan_names_the_kept_prefix_or_refuses_the_ref[no-zone,empty-zone,empty-request,nested,main]
- A checkout's push plan keeps under its branch name, with no request-branch rule — src/save_push/save_push_plan_tests.rs::save_push_plan_names_the_kept_prefix_or_refuses_the_ref[checkout]
- A checkout's diverged answer names the checkout and whoever made it; a remote's own words are left as given — src/push_answer/push_answer_for_tests.rs::save_push_answers_follow_the_save_push_contract[checkout-diverged,checkout-missing-here,checkout-remote-refused]
- Push fields are ordered and absent values are null — src/save_push/push_fields_tests.rs::push_fields_are_ordered_and_absent_values_are_null[empty,named]
- Changed and untracked paths are sorted and deduplicated; conflicted paths are excluded — src/save_push/unsaved_paths_tests.rs::unsaved_paths_combines_changed_and_untracked_in_order[empty,ordered-deduplicated]
- Paths status lists as left out of the snapshot by rule are not unsaved — src/save_push/unsaved_paths_tests.rs::unsaved_paths_combines_changed_and_untracked_in_order[built-in folders left out,configured folder left out]
- A sentence save and a no-sentence push compose ordered fields, lines, and next — src/save_push/save_push_report_tests.rs::save_push_report_composes_save_unsaved_and_push_in_order[saved,tip]
- In a checkout the save step's lines are the checkout's own save lines — src/save_push/save_push_report_tests.rs::save_push_report_composes_save_unsaved_and_push_in_order[checkout saved]
- A git failure reading the tip or the unsaved paths keeps the save's answer and names the read, exit 5; the line says the commit is saved here only when this run's save made a commit — src/save_push/read_failure_report_tests.rs::read_failure_report_keeps_the_save_and_names_the_read[saved,unchanged,tip]
- A refused or busy save stops the push while retaining its report — src/save_push/stopped_report_tests.rs::stopped_report_preserves_the_save_answer_and_appends_push_fields[refusal,busy]
- An attempt folder refuses save-push — src/save_push/save_push_attempt_refusal_tests.rs::save_push_attempt_refusal_leaves_work_untouched
- An attempt folder saves and pushes nothing — tests/save_push_runs/checkpoints.rs::save_push_checkpoints_and_retries[attempt]
- A missing checkpoint remote refuses save-push — src/save_push/no_remote_report_tests.rs::no_remote_report_refuses_before_anything_runs
- A sentence is optional and paths require one — src/save_push/save_push_args_tests.rs::save_push_args_accepts_optional_sentence_and_requires_one_for_paths[no-args,sentence,paths,path-alone,equals-path-alone,two-words]
- First push, save then repeat, unsaved paths, retry, divergence and a rebased checkpoint — tests/save_push_runs/checkpoints.rs::save_push_checkpoints_and_retries[first,saved-repeat,unsaved,retry,diverged,rebased]
- Undo after a save then a save-push takes back the save, leaves the work unsaved and the pushed checkpoint in place, and the next save-push moves the remote branch back and keeps the undone commit at the kept ref — tests/save_push_runs/checkpoints.rs::save_push_checkpoints_and_retries[undo]
- Missing remote or a path without a sentence leaves the head and log alone — tests/save_push_runs/checkpoints.rs::save_push_checkpoints_and_retries[no-remote,path-alone]
- Remote and local hook refusal and remote verification mismatch — tests/save_push_runs/checkpoints.rs::save_push_hook_and_verification_outcomes[remote-hook,local-hook,check-mismatch]
- Read --checkpoint-remote once and reject a duplicate — src/init/read_once_flag_tests.rs::each_once_flag_is_read_once_and_others_are_not[--checkpoint-remote]
- Parse the optional checkpoint remote and reject missing, empty, dashed or duplicate values — src/init/parse_init_args_tests.rs::checkpoint_remote_flag_is_optional_and_validated
- Decide a checkpoint remote write, repeat, refusal or replacement — src/init/decide_init_tests.rs::checkpoint_remote_changes_follow_init_replacement_rules
- Init writes, preserves, refuses or replaces the checkpoint remote and rejects a dashed value — tests/init_runs/init_checkpoint_remote_tests.rs::init_checkpoint_remote_cases[write,repeat,different,replace,dashed]

## init

- `--origin`, `--integration` and `--remote` are each optional; one left out is None — src/init/parse_init_args_tests.rs::each_name_is_optional
- A re-init keeps the held origin branch, integration branch or remote for each flag left out, and takes each one given — src/init/keep_held_values_tests.rs::a_name_left_out_keeps_the_held_one_and_a_name_given_stands
- A re-init keeps the held receipts, moot, checkpoint remote and join wait when none is given — src/init/keep_held_values_tests.rs::the_other_optional_keys_left_out_keep_the_held_ones
- An origin branch, integration branch or remote given where none is held is written without `--replace`; one that differs from the held value is refused naming its key, or replaced with `--replace` — src/init/decide_init_tests.rs::a_landing_name_differs_only_when_one_is_held

## absorb

- Fold two hunks of one file into the two commits that own them — tests/save_join_runs/absorb.rs::absorb_folds_two_hunks_of_one_file_into_their_owners
- Keep an executable file's 100755 mode in the commit it folds into — tests/save_join_runs/absorb.rs::absorb_preserves_executable_mode
- Propagate a Git failure during verification without moving the request ref or logging an absorb record — tests/save_join_runs/absorb.rs::absorb_propagates_verification_git_failure_without_moving_or_logging
- Leave all hunks of a commit emptied by replay and retry the rest — unreachable (absorb_rewrite.rs:34, reached only when replay_commit.rs:42 finds wuji_types::dropped_as_emptied (crates/wuji-types/src/dropped_as_emptied.rs:9) true for a later commit that owns hunks): a hunk's home is the own commit that last made every line it touches, so no later commit changed the lines an earlier hunk folds; the running tip differs from the later commit's parent only at those lines, so replaying a later commit whose tree differs from its parent still carries its own change and never comes out as the running tip's tree, and where the changes adjoin the merge conflicts instead (absorb_rewrite.rs:35)
- Skip a non-empty commit with no hunks that replay drops as emptied (absorb_rewrite.rs:33, replay_commit.rs:42, crates/wuji-types/src/dropped_as_emptied.rs:9) — unreachable: the same reason as the row above, since it holds for every later commit, with or without hunks
- Leave the nearest earlier owner's hunks when no earlier hunk matches the replay conflict paths — unreachable: the running tree differs from the replayed commit's parent only at the paths of the earlier hunks, and Git reports a conflict only at a path both sides changed, so an earlier hunk always matches
- Leave all the owner's hunks when none matches the fold conflict paths — unreachable: the fold's other side is T plus the owner's hunks, so it differs from T only at their paths, and a fold conflict always names one of them
- In a checkout, fold the checkout's unsaved fix into its own commit and move its branch — tests/save_join_runs/checkout_absorb.rs::checkout_absorb_folds_an_own_commit_into_the_branch
- In a checkout, absorb with nothing left or nothing to absorb gives next `make your change, then ccwuji save` — tests/save_join_runs/checkout_absorb.rs::checkout_absorb_folds_an_own_commit_into_the_branch
- In a checkout, refuse a held parent lock, a held own branch lock, a missing parent and a missing branch, moving nothing — tests/save_join_runs/checkout_absorb.rs::checkout_absorb_refusals_move_nothing
- A checkout's refusals and lines name no zone or request: ParentMissing, the branch line, `of this checkout` — src/absorb/absorb_join_refusal_tests.rs::absorb_join_refusal_answers, src/absorb/absorb_report_tests.rs::absorb_report_answers, src/absorb/absorb_refusal_tests.rs::absorb_refusal_answers

## join

- Refuse a join whose zone moved sideways without logging a join-zone-request record — tests/save_join_runs/zone_moved_sideways_tests.rs::zone_moved_sideways_reports_the_protected_join_refused
- Replay a clean range on the forced fallback to the same tree and commit messages as native replay — tests/save_join_runs/joins.rs::join_clean_replay_fallback_matches_native
- Refuse a join whose request changes nothing beyond its partners: exit 3, outcome nothing-to-join, request, zone and partner tips, the folder record's base and the snapshot ref unmoved — tests/save_join_runs/join_nothing_tests.rs::join_nothing_beyond_partners_is_refused_and_moves_nothing
- On a folder with no snapshot ref, a nothing-to-join refusal writes the first snapshot ref and its first line is `the snapshot ref moved as the work was saved first`; request, zone and partner tips and the folder record's base unmoved — tests/save_join_runs/join_nothing_tests.rs::join_nothing_from_an_unsaved_folder_writes_the_first_snapshot_ref
- Name the partners, or the zone at the base's short id when there are none, with the moved line first when given — src/join/nothing_to_join_report_tests.rs::nothing_to_join_report_cases[two partners, one a request; no partners, a save moved the branch first]
- Give no answer part for NothingToJoin, since follow_answer refuses it — src/join/base_answer_part_tests.rs::base_answer_part_cases[nothing to join gives none]
- Report NothingToJoin reaching join_report as a failure naming it a refusal, not files-written — src/join/join_report_tests.rs::refusal_answers_are_failures[nothing-to-join]
- Answer Joined with next `nothing to do: the request is on the zone` — src/join/answer_part_tests.rs::joined_names_the_tip_already_in_the_zone
- Answer a plain Rebased with the move line alone and next `ccwuji join`, no line about tests — src/join/answer_part_tests.rs::rebased_says_only_the_move_and_joins_next
- Answer ZoneJoined with next `nothing to do: the request is on the zone`, and a partner Rebased with the merge line alone and next `ccwuji join` — src/join/base_answer_part_tests.rs::base_answer_part_cases

## undo

- Undo the local save past a remote checkpoint of the request ref — tests/across_kits/undo_save_join_resolve/remote_mark.rs::undo_skips_a_remote_checkpoint_of_the_request_ref

## restore

- Restore the ref and its folder to their local values past a remote Done before the named operation — tests/log_restore_runs/run_restore_repeat_tests.rs::restore_preview_plans_past_a_remote_done
- Restore the ref and its folder past a remote Done with the same key — tests/log_restore_runs/run_restore_repeat_tests.rs::restore_preview_skips_a_remote_done_with_the_same_key

## resolve

- Finish, once, a resolve killed after its request ref moved, with the join-rebase intent open, without moving the ref again — tests/resolve_runs/resolve_base_tests.rs::resolve_recovers_after_rebase_ref_update_once
- Finish, once, a resolve killed with rebased_to saved and no ref moved, moving the ref to the saved commit with one intent record — tests/resolve_runs/resolve_base_tests.rs::resolve_recovers_saved_rebase_before_ref_update_once
- List each commit a continue leaves out, one line each, before every other line, with the JSON not_replayed field of full ids — tests/resolve_runs/resolve_bridge_continue_tests.rs::resolve_bridge_continue_rebased
- List the left-out commits first when the continued replay conflicts again — tests/resolve_runs/resolve_bridge_continue_tests.rs::resolve_bridge_continue_conflicted
- Add no not-replayed line and no not_replayed field when a continue leaves nothing out — tests/resolve_runs/resolve_bridge_continue_tests.rs::resolve_bridge_continue_without_omissions
- Put the not-replayed lines ahead of the finished-move lines — src/resolve/resolve_report_tests.rs::not_replayed_commits_come_before_the_finished_move
- List a zone resolve's not-replayed commits first, from Paused or Moved — src/resolve/zone_resolve_report_tests.rs::zone_resolve_report_answers_each_run_as_03_says
- Refuse a pause on a partner's commit with exit 3, owner this request, the fresh-replay next naming the paused files, the request tip and the state file, and JSON fresh_replay, moving no ref and keeping the state and the folder's files — tests/resolve_runs/resolve_bridge_continue_tests.rs::resolve_bridge_continue_refuses_a_partner_pause_without_changes
- Refuse a zone resolve's pause on a partner's commit with exit 3, owner the zone's coordinator, the fresh-replay next naming the pause's files and resolved paths sorted, the short tip and the zone state file, ending 'then ccwuji after-publish --move <zone>', and JSON fresh_replay — src/resolve/zone_resolve_error_report_tests.rs::zone_resolve_error_report_answers_each_arm_as_03_says, tests/across_kits/zone_pause/partner_pause.rs::zone_resolve_refuses_a_partner_pause_with_fresh_replay
- Refuse each repeat zone resolve with markers left with exit 1 still-marked, naming the file with its marker line numbers and next 'fix the files, then ccwuji resolve --actor <name>', leaving the pause file, the folder's files and every ref unchanged and no marker in any commit of the zone ref or refs/wuji; a clean resolve then commits the folder's bytes and its answer names no conflicted path — tests/across_kits/zone_pause/zone_resolve_repeat.rs::zone_resolve_repeat_with_markers_leaves_the_pause_unchanged
- Commit the folder's bytes for a conflicted file the zone tip lacks that the snapshot cap refuses, after marked repeats that change nothing, the replayed commit holding them and the clean answer naming no conflicted path — tests/across_kits/zone_pause/zone_resolve_repeat.rs::zone_resolve_repeat_with_markers_over_the_cap
- Commit the folder's bytes for a conflicted file under an excluded build dir, after marked repeats that change nothing, the clean answer naming no conflicted path — tests/across_kits/zone_pause/zone_resolve_repeat.rs::zone_resolve_repeat_with_markers_in_an_excluded_build_dir
- Name the written files sorted once each, the short tip and the state file in the fresh-replay next, or the paused replay's files and state file when no pause is read — src/join/fresh_replay_tests.rs::fresh_replay_names_what_to_put_back_and_remove
- Replace the fallback fresh-replay next and field with the full one read from the pause — src/resolve/with_fresh_replay_tests.rs::with_fresh_replay_gives_one_full_field_and_the_new_next
- Put the not_replayed lines before a refused report's lines and add the field, leaving the report unchanged for an empty list — src/resolve/with_not_replayed_tests.rs::with_not_replayed_lists_the_commits_before_a_refused_moves_lines
- List the not_replayed commits first, with the field, when a Rebased resolve's folder move is refused — tests/resolve_runs/resolve_bridge_continue_tests.rs::resolve_bridge_continue_move_refusal_lists_not_replayed_first
- List the not_replayed commits first, with the field, when a Rebased checkout resolve's final base read fails — tests/resolve_runs/checkout_resolve_base_read_tests.rs::checkout_resolve_base_read_failure_lists_not_replayed
- Say a resolve that left its partners stands on the zone tip without them, with no line about tests — src/resolve/left_set_report_tests.rs::left_set_report_cases

## folder request --with <zone>@<pin>

- An abbreviated pin naming no commit is refused with exit 3 and nothing made — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_unknown_abbrev_refused
- A 4-digit pin shared by two commits on the partner zone is refused with exit 3 and nothing made — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_ambiguous_abbrev_refused
- A lower-case 8-digit pin of the partner tip records the full 40-character tip — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_known_abbrev_made
- An upper-case 8-digit pin of the partner tip records the full 40-character tip — tests/folder_runs/partner_pin_abbrev_tests.rs::partner_pin_known_abbrev_made

## folder refresh --with <zone>

- A zone path naming a file that exists only on the partner merge puts its parent folder in the cone, and the file's bytes land — tests/folder_runs/run_folder_refresh_with_tests.rs::adr47_refresh_with_lands_nested_partner_file

## commit-files

- Unchanged content answers Same without running a refusing pre-commit hook, nothing moved or recorded — tests/land_runs/run_commit_files_hooks_tests.rs::commit_files_hook_is_not_run_when_paths_are_same

## status

- Report a pending join folder move past a remote checkpoint of the request ref — tests/across_kits/undo_save_join_resolve/remote_mark.rs::status_finds_a_pending_join_move_past_a_remote_checkpoint
- Status skips a listed worktree gone by the time it is read, recorded or not, and still answers for the live peer's overlap — tests/status_need_runs/status_vanished_listed_tests.rs::status_skips_a_listed_folder_gone_at_its_read
- Status answers for the live peer's overlap when another listed peer folder is gone — tests/status_need_runs/status_gone_listed_tests.rs::status_reports_live_overlap_when_another_peer_folder_is_gone
- A present peer folder whose record cannot be read refuses status with exit 5 — tests/status_need_runs/status.rs::status_corrupt_peer_record_fails_instead_of_claiming_no_overlap
- Give a joined request's status next `nothing to do: the request is on the zone` — src/status/status_next_tests.rs::one_state_per_phase_gives_that_phases_answer

## a folder that is not there

- The shared base read answers Gone on a failed read when the folder is absent — ../verbs/src/request_base/read_request_base_tests.rs::read_request_base_distinguishes_missing_folder_from_record_failure[missing absent,error absent], ../verbs/src/request_base/read_base_of_tests.rs::read_base_of_answers_gone_only_when_the_folder_does_not_stand[checkout error absent,checkout missing absent]
- A rewrite failure retains earlier lines, reports a gone folder and otherwise describes why its record was not rewritten — src/join/rewrite/rewrite_failure_report_tests.rs::rewrite_failure_report_preserves_prior_effects_and_describes_failure[gone,gone after done,undo earlier,failed after done,failed onto,failed without onto]
- A failed common-directory read names the verb's absent own folder, or reports the repository failure when that folder stands — src/shell/common_read_report_tests.rs::common_read_report_uses_the_verbs_own_folder, src/shell/run_in_tests.rs::a_given_folder_verbs_failed_common_read_takes_the_agent_words_or_the_reads_own_failure
- given_folder gives the path that release, widen, narrow, refresh or remove was given, and none for any other folder sub-verb or a line that does not parse — src/folder/args/given_folder_tests.rs::given_folder_is_the_path_of_a_verb_that_acts_on_a_standing_folder[release,widen,narrow,refresh,remove,zone,new,request,restart,attempts,keep,drop,unparsable]

- A no-folder answer for the verb's own folder is exit 3, outcome `folder-gone`, with JSON `folder`; one for any other folder stays the GitError it is — src/folder/request/own_folder_gone_tests.rs::only_the_verbs_own_missing_folder_is_folder_gone, src/folder/cone/cone_verb_error_tests.rs::cone_verb_error_answers_not_a_folder_by_kind_and_passes_the_rest_on, src/folder/request/own_folder_gone_tests.rs::need_error_report_distinguishes_missing_folders
- When an earlier step already moved something, its lines come first and the folder-gone line reads `no folder at <folder>; nothing else changed` — src/folder/request/own_folder_gone_tests.rs::only_the_verbs_own_missing_folder_is_folder_gone
- status's saved-state read and the snapshot verb answer `folder-gone` for their own missing folder, including a GitError inside Trailers or IndexNotSet (IndexNotSet's branch line first) — src/folder/request/own_folder_gone_tests.rs::saved_state_report_distinguishes_missing_folders, src/folder/request/own_folder_gone_tests.rs::snapshot_error_report_distinguishes_missing_folders
- join, resolve, absorb, undo and zone resolve answer a JoinRunError's no-folder GitError for their own folder as `folder-gone`, the moved line first; another folder's stays their refusal — src/folder/request/own_folder_gone_tests.rs::join_refusal_report_distinguishes_missing_folders, src/folder/request/own_folder_gone_tests.rs::resolve_refusal_report_distinguishes_missing_folders, src/folder/request/own_folder_gone_tests.rs::absorb_join_refusal_distinguishes_missing_folders, src/folder/request/own_folder_gone_tests.rs::restore_check_report_distinguishes_missing_folders, src/folder/request/own_folder_gone_tests.rs::zone_resolve_error_report_distinguishes_missing_folders
- join_run_git_error finds the GitError in JoinRunError::Git, JoinRunError::Replay(JoinError::Git) and JoinRunError::Oplog(OplogError::Git), and nothing in any other error — src/join/join_run_git_error_tests.rs::join_run_git_error_finds_git_errors_in_join_shapes
- with_followed puts the followed zone folder's line just before a `folder-gone` answer's last line and leaves its owner and next; on any other answer it adds the line last and, when the note has a next, names the zone's coordinator and joins the nexts; with no followed folder the answer is unchanged — src/join/follow_answer_tests.rs::with_followed_preserves_folder_gone_and_combines_other_notes
- own_folder_gone, which the own-folder sites in keep, release, remove --drop and the join, resolve and undo moves answer through, puts the earlier lines first; those sites' own wiring, and finish_pending_move passing the caller's earlier lines on, has no test, since the folder must vanish mid-run after the folder context is read; the record rewrites in join, resolve, undo and release answer through rewrite_base_record, whose arms the next rows test — src/folder/request/own_folder_gone_tests.rs::only_the_verbs_own_missing_folder_is_folder_gone
- rewrite_base_record, when the current base cannot be read and the folder stands, fails with the earlier lines first, then that the record was not rewritten to the base, and why — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[read failed standing]
- rewrite_base_record, when the current base cannot be read and the folder is absent, answers `folder-gone` with the earlier and done lines first — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[read failed gone]
- rewrite_base_record answers false and leaves the record as it is when it already holds the base and partners — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[current equals base]
- rewrite_base_record writes the base and its partners to a request folder's record and answers true — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[request rewritten]
- rewrite_base_record writes the base to a checkout's record and answers true — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[checkout rewritten]
- rewrite_base_record answers `folder-gone` with the earlier and done lines first when the rewrite finds no folder, and the record keeps its base — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[rewrite folder gone]
- rewrite_base_record, when the rewrite refuses a zone folder, fails with the earlier lines first, names the zone's coordinator as owner, and the record keeps its base — src/join/rewrite/rewrite_base_record_tests.rs::rewrite_base_record_answers_each_arm[rewrite zone refused]
- rewritten_base_line names the folder and the base its record was rewritten to — src/save/rewritten_base_line_tests.rs::rewritten_base_line_names_the_folder_and_base
- zone_paths_line names the paths set, or that the zone folder already holds the zone's paths — src/folder/zone/zone_paths_line_tests.rs::zone_paths_line_describes_the_paths_change
- A harness verb given a deleted folder's path answers exit 3, outcome `folder-gone`, with JSON `folder` the path given — tests/across_kits/folder_gone.rs::folder_widen_reports_a_deleted_wuji_folder
- When `folder refresh` reads a deleted folder by path, read_folder_at answers exit 3, outcome `folder-gone`, with JSON `folder` the path given and the line `no folder at <folder>; nothing changed` — tests/across_kits/folder_gone.rs::folder_refresh_reports_a_deleted_wuji_folder
- When `folder restart` finds its zone folder deleted, it answers exit 3, outcome `folder-gone`, with JSON `folder` the zone folder's path and the line `no folder at <folder>; nothing changed` — tests/across_kits/folder_gone.rs::folder_restart_reports_a_deleted_wuji_folder
- own_folder_error_report answers `folder-gone` for the folder verb's own missing folder, and folder_error_report's answer for another folder or any other error — src/folder/request/own_folder_error_report_tests.rs::own_folder_error_report_answers_folder_gone_for_its_own_folder_alone
- own_folders_error_report answers `folder-gone` under the verb given for that verb's own missing folder, the earlier lines first and then `nothing else changed` when it is given any, and folders_error_report's answer for another folder — src/upkeep/own_folders_error_report_tests.rs::own_folders_error_report_answers_folder_gone_for_its_own_folder_alone

## after-publish

- After-publish skips a listed worktree gone by the time it is read, recorded or not, and still moves the named zone — tests/land_runs/run_after_publish_vanished_tests.rs::after_publish_skips_a_listed_folder_gone_at_its_read
- Refuse a pause on a partner's commit with exit 3, owner the zone's coordinator, the fresh-replay next ending 'then repeat the same command' — src/after_publish/after_publish_error_report_tests.rs::a_pause_on_a_partners_commit_is_refused_to_the_zones_coordinator

## landing

- Refuse a pause on a partner's commit with exit 3, owner the zone's coordinator, the fresh-replay next ending 'then repeat the same command' — src/landing/join_error_report_tests.rs::each_join_error_is_its_report
- Publish, with or without --no-push, answers CheckedOut with exit 3, outcome checked-out, a line per path '<branch> is checked out at <path>, so moving it would leave that checkout's files behind the branch' then 'nothing was pushed or moved', owner 'whoever works in <path>', next 'git -C <path> switch --detach, then repeat the same command', and JSON branch, checked_out and pushed false last — src/landing/publish_error_report_tests.rs::a_checked_out_branch_is_refused_with_pushed_false_last
- Promote answers CheckedOut with the same exit, outcome, lines, owner and next, and JSON branch and checked_out without pushed — src/promote/promote_error_report_tests.rs::promote_error_report_cases
- Publish-hotfix keeps the CheckedOut report, its next unchanged, under its own verb — src/publish_hotfix/as_publish_hotfix_tests.rs::as_publish_hotfix_cases
- A CheckedOut report of two or more paths joins the owner's paths with ' and ' and gives next one switch per path after 'in each checkout named: ', and a path that needs quoting is a fill-in word in next alone — src/landing/checked_out_report_tests.rs::checked_out_report_cases
- Give a landed squash next `ccwuji publish --actor <name>, or ccwuji back-out --actor <name>` — src/land/land_report_tests.rs::landed_in_a_batch_of_one_keeps_todays_lines_and_names_itself_as_the_batch
- Give an evidence refusal's next as the record step and the same verb, with no proof condition — src/landing/evidence_refusal_report_tests.rs::each_refusal_is_reported_for_its_verb
- Give evidence list's next `record each missing name: ccwuji evidence add <name> <commit> --actor <name>` — src/evidence/evidence_list_report_tests.rs::evidence_list_report_lists_records_then_the_gaps_by_stage

## overlap

- Refuse a pause on a partner's commit with exit 3, owner the zone's coordinator, the fresh-replay next ending 'then repeat the same command' — src/overlap/overlap_error_report_tests.rs::a_pause_on_a_partners_commit_is_refused_to_the_zones_coordinator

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

## sweep

- Each folder sweep_build could not read is a `left unreadable folder <path>: <why>` line and a JSON `unreadable` {path, why} entry, changing neither exit nor outcome: an unreadable folder beside a removed build dir is swept, named after the build dir line — src/sweep/sweep_report_unreadable_tests.rs::sweep_report_unreadable_cases
- The same with only an unreadable folder: only an unreadable folder is nothing to sweep — src/sweep/sweep_report_unreadable_tests.rs::sweep_report_unreadable_cases
- Unreachable and unreadable folders share one next — src/sweep/sweep_report_unreadable_tests.rs::sweep_report_unreadable_cases
- An unreadable folder's next comes before a held folder's drop, the held line still printed — src/sweep/sweep_report_unreadable_tests.rs::sweep_report_unreadable_cases
- End to end, sweep leaves a folder it cannot read and names it unreadable — tests/across_kits/snapshot_overlap_disk_sweep/sweep.rs::sweep_leaves_a_folder_it_cannot_read_and_names_it_unreadable
- Each present checkout is listed first with the line `<path> is a checkout of <parent> on <branch>`, the rest of the answer unchanged — src/sweep/with_listed_checkouts_tests.rs::each_checkout_is_listed_first_and_the_rest_of_the_answer_stands
- `--ref` takes a kept ref and a dropped ref by full name — src/sweep/parse_sweep_args_tests.rs::a_kept_ref_and_a_dropped_ref_are_taken_by_name

## folder new

- An invalid `--parent` or `--branch` is exit 2, usage, `<name> is not a valid branch name`; identical names are exit 3, refused, with no folder made or operation logged — tests/folder_runs/run_folder_new_tests.rs::run_folder_new_rejects_invalid_or_identical_branch_names

## folder remove

- Supply an origin only for a request folder whose config names one; none for a checkout or without a config origin — src/folder/remove/remove_origin_tests.rs::origin_is_only_supplied_for_a_request_folder_when_configured
- A request contained in its zone is removed without a config origin — tests/folder_runs/run_folder_remove_tests.rs::a_request_contained_in_its_zone_is_removed_without_an_origin
- A checkout contained in its parent is removed with or without a config origin — tests/folder_runs/run_folder_remove_tests.rs::a_checkout_contained_in_its_parent_is_removed_with_or_without_an_origin
- A branch not on its parent is reported as a refusal with that next and owner this checkout on the sweep and uninit paths — src/upkeep/folders_error_report_tests.rs::a_checkout_not_on_its_parent_is_refused
- sweep lists a checkout not on its parent after the deleted refs — src/sweep/sweep_build_failure_report_tests.rs::a_checkout_not_on_its_parent_is_listed_after_deleted_refs

## folder remove, in a checkout

- Take the parent's join lock where a request folder takes its zone's — src/lock/join_lock_of_tests.rs::a_checkout_takes_its_parents_join_lock_and_a_folder_its_zones
- Removed: name the parent and branch, and the kept ref with JSON `kept` {ref, on `parent`}, a ref kept on Zone (an old op-log entry) read as the parent too; JSON `branch` and `parent` in place of `zone` and `request` — src/folder/remove/folder_removed_report_tests.rs::a_checkout_removed_names_its_parent_and_its_kept_ref
- `--drop`: name the kept refs under refs/wuji/kept/ — src/folder/remove/request_dropped_report_tests.rs::a_checkout_dropped_names_its_kept_refs
- `--force`: name the kept refs under refs/wuji/kept/ — src/folder/remove/force_removed_report_tests.rs::a_checkout_removed_by_force_names_its_kept_refs
- Refused as not joined, or with its HEAD elsewhere: owner this checkout, a next that names its parent or branch — src/folder/remove/removal_refused_report_tests.rs::a_checkout_refused_removal_is_told_of_its_parent_and_never_of_a_request

## runs_on_defaults

- `status` in a checkout can run on defaults — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[1]
- `status` in a request folder cannot — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[2]
- `status` outside a folder cannot — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[3]
- `snapshot` can run on defaults when the shell must read the checkout record itself — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[4]
- `folder new` can run on defaults before its target exists — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[5]
- `folder remove` can run on defaults for a checkout target — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[6]
- `folder remove` cannot run on defaults for a request folder target — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[7]
- `folder remove` cannot run on defaults when the target record cannot be read — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[8]
- `folder widen` can run on defaults for a checkout target — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[9]
- `folder narrow` can run on defaults for a checkout target — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[10]
- `folder zone` outside a checkout cannot run on defaults — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[11]
- `land` in a checkout cannot run on defaults — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[12]
- `publish` cannot run on defaults when the shell reads the checkout record itself — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[13]
- `guard status` in a checkout cannot run on defaults — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[14]
- `save` in a checkout can run on defaults — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[15]
- `push` can run on defaults outside a folder, in a checkout and in a request folder — src/shell/runs_on_defaults_tests.rs::runs_on_defaults_cases[16,17,18]
- `land` in a checkout without config refuses with `no-config` and leaves ordinary refs unchanged — tests/checkout_parent_follow.rs::land_in_a_checkout_without_config_refuses_without_moving_refs

## the agent verbs in a checkout

- `--with` is exit 2, usage, `a checkout has no partners; --with is not a checkout verb`, and only in a checkout — src/shell/checkout_with_refusal_tests.rs::partners_are_a_usage_error_in_a_checkout_only
- A usage answer names its own verb's forms only — src/shell/with_own_usage_tests.rs::only_an_agent_verbs_usage_answer_in_a_checkout_loses_the_verb_list
- A refusal's next names the checkout, worded when the report is built — src/join/move_refusal_report_tests.rs::a_folders_variant_is_refused_with_the_cli_line_not_folders_text
- A missing branch's owner and next name the checkout — src/status/missing_branch_report_tests.rs::missing_branch_reports_name_the_owner_and_next_step
- A HEAD without a change ID is named as the checkout's, and next asks whoever made the checkout — src/save/save_error_report_tests.rs::a_head_without_a_change_id_is_refused_naming_the_commit
- save-push with the checkout's branch deleted is exit 3, refused, its owner and next naming the checkout — tests/save_push_runs/checkout.rs::save_push_in_a_checkout_with_a_deleted_branch_names_the_checkout
- Lock join-<parent>, the lock key of the parent without refs/heads/, a slash parent included — src/save/checkout_lock_tests.rs::a_checkout_locks_its_parents_short_name
- Lock join-<own branch>, the lock key of the checkout's branch without refs/heads/ — src/save/checkout_branch_lock_tests.rs::a_checkout_locks_its_own_short_branch_name
- Only a checkout has its own branch lock beside its parent's or zone's — src/lock/own_lock_of_tests.rs::only_a_checkout_has_its_own_branch_lock
- save, save-push, join, undo, resolve, folder remove, folder remove `--drop` and folder remove `--force` hold the checkout's own branch lock, and refuse busy with no ref moved when it is held — tests/save_join_runs/checkout_two_locks.rs::checkout_commands_refuse_a_held_own_branch_lock_without_moving_refs
- save and snapshot target the full branch ref and act as its short name — src/save/checkout_target_tests.rs::a_checkout_target_holds_the_full_branch_and_acts_as_its_short_name
- save checks the refuse list and no path as outside — src/save/whole_tree_save_rule_tests.rs::a_checkout_save_keeps_the_refuse_list_and_has_no_outside_check
- A path the refuse list stops names no request — src/save/checkout_paths_refused_report_tests.rs::a_checkouts_refused_path_names_no_request
- save names the commit and the branch, with no change ID — src/save/checkout_save_report_tests.rs::a_checkout_save_names_its_branch_and_no_change_id_or_request
- save says first that it finished a move a join left — src/save/checkout_save_report_tests.rs::a_checkout_save_says_first_that_it_finished_the_move
- Only a join that was the last op to move the branch leaves the folder behind — src/save/find_checkout_move_tests.rs::a_checkout_is_left_behind_only_by_a_join_that_moved_its_branch_last
- A move that cannot finish is exit 3, left-behind, one line per file in the way — src/save/left_behind_report_tests.rs::a_checkout_left_behind_names_its_branch_and_each_file_in_the_way
- need takes `.`, and each cleaned path once in the order given — src/need/checkout_need_paths_tests.rs::a_checkouts_need_paths_are_cleaned_once_each_in_order_and_take_the_whole_tree
- status is one line per fact with its JSON members — src/status/checkout_status_report_tests.rs::a_checkouts_status_is_one_line_per_fact
- request_of_target refuses a checkout by its kind: exit 3, `<path> is a Wuji checkout, which has no zone, request or attempt` — src/save/request_of_target_tests.rs::a_request_target_gives_its_names_and_a_checkout_target_is_refused_by_its_kind
- join checks who has the parent checked out only when it would move the parent: the parent's tip is in the branch, the checkout has work of its own (unsaved work included), and it is not nothing of its own (the tip's tree equals the base's while commits sit above the base; a branch with no commits since its base is never nothing of its own) — src/join/checkout/checkout_join_moves_parent_tests.rs::a_checkouts_join_moves_its_parent_only_forward_onto_work_of_its_own
- The parent checked out in a worktree that is not a checkout of it is exit 3, `checked-out`, one line per path — src/join/checkout/parent_checked_out_report_tests.rs::a_checkouts_parent_checked_out_elsewhere_is_one_line_per_path
- A checkout on the parent with unsaved changes is exit 3, `checked-out`, next `cd <path> && ccwuji save, then repeat the same command` — src/join/checkout/parent_unsaved_report_tests.rs::a_checkout_on_the_parent_with_unsaved_changes_is_told_to_save
- A checkout on the parent with unsaved changes refuses the join with no ref moved; once it is saved, the join that moves the parent leaves that checkout's HEAD on the parent's new tip, plain and slash parent — tests/checkout_parent_follow.rs::checkout_parent_with_unsaved_changes_refuses_then_follows_join
- A checkout on the parent that did not follow the move is `checkout <path> not moved: <why>` — src/join/checkout/not_followed_line_tests.rs::a_checkout_that_did_not_follow_its_branch_is_named_with_why
- join's answers (moved forward, repeat, rebased, conflicted) name the branch and the parent — src/join/checkout/checkout_answer_part_tests.rs::each_checkout_answer_names_the_branch_and_its_parent
- An answer only a partners' join gives is none of a checkout's — src/join/checkout/checkout_answer_part_tests.rs::an_answer_only_a_partners_join_gives_is_no_checkout_answer
- join's report has JSON `branch` and `parent`, and ends with each checkout that was not moved — src/join/checkout/checkout_join_report_tests.rs::a_checkouts_join_names_branch_and_parent_and_ends_with_each_checkout_not_moved
- Nothing to join names the branch, the parent and the base — src/join/checkout/checkout_nothing_to_join_report_tests.rs::a_checkout_with_nothing_of_its_own_names_its_branch_and_parent
- join's refusals name the checkout, its branch and its parent; a missing parent is `<parent> does not exist` — src/join/checkout/checkout_join_refusal_report_tests.rs::each_checkout_refusal_names_the_checkout_its_branch_and_its_parent
- A parent moved by someone else is exit 3, next the log of that ref — src/join/checkout/checkout_join_refusal_report_tests.rs::a_parent_moved_by_someone_else_is_read_from_the_log_by_the_checkout
- A folder move refused after a rebase names the checkout's branch — src/join/checkout/checkout_move_refusal_report_tests.rs::a_checkouts_refused_move_names_the_checkouts_branch
- resolve's finished replay is rebased onto the parent, with the snapshot in JSON — src/resolve/checkout_resolve_report_tests.rs::a_checkouts_finished_resolve_is_rebased_onto_its_parent
- resolve's first run lists the files it wrote — src/resolve/checkout_resolve_report_tests.rs::a_checkouts_first_resolve_lists_the_files_it_wrote
- resolve's refusals name the checkout and its branch — src/resolve/checkout_resolve_refusal_report_tests.rs::a_checkouts_resolve_refusal_names_the_checkout_and_its_branch
- Edits in the way after a resolve name the parent and the snapshot that keeps them — src/resolve/checkout_resolve_move_refusal_report_tests.rs::a_checkouts_edits_in_the_way_after_a_resolve_name_the_parent_and_the_snapshot_that_keeps_them
- undo of a completed join is exit 3: the parent holds it — src/undo/checkout_joined_refusal_tests.rs::a_checkouts_completed_join_belongs_to_its_parent
- undo's owner names whoever made the checkout, worded when the report is built — src/undo/undo_refusal_tests.rs::a_completed_join_is_refused_to_the_holders_overseer
- undo's next asks whoever made the checkout, worded when the report is built — src/undo/undo_error_report_tests.rs::a_ref_moved_since_outside_wuji_is_refused_saying_so
- save-push in a checkout that pushes, or finds the branch already pushed, has next `nothing to do` — tests/save_push_runs/checkout.rs::save_push_in_a_checkout_keeps_the_rewritten_remote_branch
- A save-push without a sentence in a checkout says first the checkout's finished-move line — src/save_push/save_step_part_tests.rs::with_no_sentence_the_part_says_only_the_finished_move[checkout, finished move]
- save-push with a sentence over an unfinished join rebase and an unborn HEAD names the checkout and moves nothing — tests/save_push_runs/checkout_pending_move_head_tests.rs::save_push_in_a_checkout_with_an_unfinished_rebase_and_unborn_head_names_the_checkout
- undo's and resolve's snapshot ref is refs/wuji/checkout-snap/<branch>; a branch outside refs/heads/, an invalid ref name or a failed check is exit 5, failed, under the verb — src/join/checkout/checkout_snapshot_ref_tests.rs::a_checkouts_snapshot_ref_is_named_or_refused_under_the_verb
- undo refuses an invalid snapshot ref before the lock, exit 5, nothing changed — tests/across_kits/undo_save_join_resolve/checkout_snapshot_ref.rs::checkout_undo_refuses_an_invalid_snapshot_ref_before_the_lock
- A resolve's move refusal names who changed the paths, the zone for a request and the parent for a checkout — src/resolve/resolve_move_refusal_report_tests.rs::edits_on_zone_changed_paths_are_named_with_the_snapshot_that_keeps_them, src/resolve/checkout_resolve_move_refusal_report_tests.rs::a_checkouts_edits_in_the_way_after_a_resolve_name_the_parent_and_the_snapshot_that_keeps_them
- need's and join's not-a-folder next is the holder's — src/need/need_error_report_tests.rs::a_folder_without_a_record_is_refused_naming_the_folder_and_why, src/join/rewrite/rewrite_refusal_tests.rs::rewrite_refusal_refuses_a_not_a_folder_and_keeps_any_other_failure
- Joined's next is the holder's — src/join/answer_part_tests.rs::joined_names_the_tip_already_in_the_zone, src/join/checkout/checkout_answer_part_tests.rs::each_checkout_answer_names_the_branch_and_its_parent

## a partly removed folder

- `removal_refused_report` gives the same partial removal failure and cleanup steps for a checkout and a request — src/folder/remove/removal_refused_report_tests.rs::a_checkout_refused_removal_is_told_of_its_parent_and_never_of_a_request
- `folders_error_report` reports partial removal as failed under the given verb, with both lines, owner and cleanup steps — src/upkeep/folders_error_report_tests.rs::folder_unreachable_is_refused_and_step_refused_failed_with_folder_refusals_next
- `sweep_build_failure_report` lists deleted refs before the partial removal failure and keeps the `deleted` field — src/sweep/sweep_build_failure_report_tests.rs::lock_and_removal_reports_follow_the_deleted_refs
- `folders_refused_report` reports hooks removed, state kept and set-aside status before the partial removal failure — src/uninit/folders_refused_report_tests.rs::partly_removed_reports_kept_state_and_set_aside_status
- `uninit_set_aside_failure_report` puts the partial removal failure after the set-aside, kept-state and guard lines and directs cleanup instead of another uninit — src/uninit/uninit_set_aside_failure_report_tests.rs::partly_removed_follows_set_aside_and_guard_lines
- `attempts_stopped_report` with no refusal takes the first failed checkout's own exit, outcome, owner, next and fields, as `folder_error_report` answers that error alone (held lock 4 `busy` with JSON `holder_pid`, `holder_host`, `holder_key` and `since` before `made`; Io, Git, StepRefused and PartlyRemoved 5 `failed`; RemovedMeanwhile 3 `folder-gone`; Record 3 `refused`); a lock fault in any checkout or in the refusal still outranks it; a held-lock refusal keeps its holder fields before `made` — src/folder/attempts/attempts_stopped_report_tests.rs::attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults
- `attempts_stopped_report` answered by a lock BadName (in any checkout or in the refusal) over a held lock carries none of the held lock's `holder_pid`, `holder_host`, `holder_key` or `since`, only `made` — src/folder/attempts/attempts_stopped_report_tests.rs::attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults
- join's move refusal never pairs a partly removed folder with exit 3: `folder_refusal` answers it with failure, so it takes the failure path, exit 5, `failed` — src/join/move_refusal_report_tests.rs::a_partly_removed_folder_fails_and_is_never_refused
- `folder remove --drop` on a folder git half-removed answers exit 5, `failed`, with the partly removed line and never "nothing else changed" — tests/folder_runs/run_folder_remove_drop_tests.rs::drop_partly_removed_folder_does_not_say_nothing_else_changed

## a folder removed meanwhile

- RemovedMeanwhile reports JSON `folder` with the removed path, including after earlier work — src/upkeep/folders_error_report_tests.rs::a_folder_removed_meanwhile_is_folder_gone, src/integration_folder/integration_move_error_report_tests.rs::integration_move_error_report_keeps_done_before_each_error, src/join/move_refusal_report_tests.rs::a_folder_removed_meanwhile_reports_folder_gone_after_the_snapshot_move, src/restore/restore_move_refused_tests.rs::restore_move_refused_words_each_move_error_with_its_owner, src/sweep/sweep_build_failure_report_tests.rs::lock_and_removal_reports_follow_the_deleted_refs, src/folder/attempts/attempts_stopped_report_tests.rs::attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults

- FolderError::RemovedMeanwhile answers exit 3, outcome `folder-gone`, with what earlier ops moved reported first — src/folder/attempts/attempts_stopped_report_tests.rs::attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults, src/upkeep/folders_error_report_tests.rs::a_folder_removed_meanwhile_is_folder_gone, src/restore/restore_move_refused_tests.rs::restore_move_refused_words_each_move_error_with_its_owner, src/integration_folder/integration_move_error_report_tests.rs::integration_move_error_report_keeps_done_before_each_error, src/join/move_refusal_report_tests.rs::a_folder_removed_meanwhile_reports_folder_gone_after_the_snapshot_move, src/folder/request/own_folder_gone_tests.rs::need_error_report_distinguishes_missing_folders, src/sweep/sweep_build_failure_report_tests.rs::lock_and_removal_reports_follow_the_deleted_refs

## uninit

- Name each ref under refs/wuji/kept/ not held elsewhere as check 5, `<ref> keeps a removed checkout's work`, with a dropped ref's next — src/uninit/uninit_findings_tests.rs::uninit_findings_cases
- uninit removes a gone checkout's worktree entry — tests/uninit_runs/checkouts.rs::gone_checkout_with_snapshot_work_refuses_then_removes_once_kept
- uninit of a published and after-published repository answers `removed`: Wuji's state, request and zone folders, zone, request, try and `refs/wuji/` refs and both hooks are gone, main, integration and the remote are unchanged, and a repeat answers `nothing` — tests/uninit_runs/uninit.rs::uninit_removes_clean_state_and_repeat_is_nothing
- uninit over a request with unsaved work answers exit 3, `work-left`, naming the request folder; refs, worktrees, the unsaved file, the zone folder, the config and both hooks are unchanged — tests/uninit_runs/uninit.rs::unsaved_request_refuses_without_changes
- With no config, uninit clears a dead holder's lock and the state folder when nothing is left (exit 0, `nothing`), and keeps both when something is left (exit 3, `no-config`) — tests/uninit_runs/no_config.rs::no_config_clears_dead_locks_only_when_nothing_is_left
- A stray file in the locks folder is named as left in Wuji's state: exit 5, `failed`, next repeats the command, the file is kept, and once it is deleted a repeat answers `nothing` and removes the state folder — tests/uninit_runs/leftover.rs::a_stray_file_in_the_locks_folder_is_named_and_uninit_fails
- A lock held by a live process answers exit 4, `busy`, naming the lock file, with the config kept; once the lock is gone uninit answers `removed` — tests/uninit_runs/leftover.rs::a_live_holder_lock_is_busy_and_the_state_is_kept

## folder drop

- An orphan attempt folder that cannot be reached is answered as folder remove answers one: exit 3, refused, the folder named as one that cannot be reached, nothing changed, remove's next — tests/folder_runs/run_folder_drop_tests.rs::run_folder_drop_answers_an_unreachable_orphan_attempt_folder

## folder keep

- An orphan attempt folder that cannot be reached is answered as folder remove answers one: exit 3, refused, the folder named as one that cannot be reached, nothing changed, remove's next — tests/folder_runs/run_folder_keep_tests.rs::run_folder_keep_answers_an_unreachable_orphan_attempt_folder
- Keeping a saved attempt answers `kept`, moves the request branch and folder to its tip, removes the attempt folders and try branches, keeps both snapshot refs and logs a `folder-keep` op under the `--actor` — tests/folder_runs/run_folder_keep_tests.rs::keep_of_a_saved_attempt_moves_the_request_to_it_and_removes_the_attempts
- A branch-only attempt with no folder and no snapshot ref does not stop the keep: the `folder-keep` op records its try branch deleted and no snapshot ref is made for it — tests/folder_runs/run_folder_keep_tests.rs::keep_over_a_folderless_attempt_with_no_snapshot_goes_ahead
- A folderless attempt whose snapshot ref holds another tree than its branch keeps that snapshot ref unchanged through the keep — tests/folder_runs/run_folder_keep_tests.rs::keep_over_a_folderless_attempt_with_a_different_snapshot_tree_keeps_its_snapshot
- An attempt with unsaved work is refused, exit 3, next to repeat once each listed attempt's work is saved; nothing changes and no op is logged — tests/folder_runs/run_folder_keep_tests.rs::an_unsaved_attempt_is_refused_and_nothing_changes
- A request folder with unsaved work is refused, exit 3, next to repeat once it is saved; nothing changes and no op is logged — tests/folder_runs/run_folder_keep_tests.rs::a_request_folder_with_unsaved_work_is_refused_and_nothing_runs
- A held folder lock while re-making orphan attempts answers exit 4, `busy`, with the folder already re-made reported first and `nothing set aside` last — tests/folder_runs/run_folder_keep_tests.rs::keep_remake_busy_reports_remade_before_nothing_set_aside
- An orphan attempt that lost its try branch is re-made (a `folder-branch` op) and the keep of another attempt finishes in the same command — tests/folder_runs/run_folder_keep_tests.rs::an_orphan_attempt_is_remade_and_the_keep_of_another_finishes_in_one_command
- A keep killed between its op and the request folder's move is finished by a plain repeat, which answers `already-done` — tests/folder_runs/run_folder_keep_tests.rs::a_keep_killed_between_its_op_and_the_folder_move_is_finished_by_a_plain_repeat

## install

- Write the skill text as SPEC-cli 07 gives it, its join row and Joined and Rebased lines with no test advice — src/install/skill_text_tests.rs::skill_matches_specification

## help

- save-push's help line says `push your branch` — src/help/program_help_lines_tests.rs::the_agent_rows_are_padded_to_the_longest_term
- Print the operator flow's five standalone steps as SPEC-cli 08 gives them — src/help/operator_help_lines_tests.rs::the_five_standalone_steps_in_order
- Print the zone and landing flow's seven steps as help landing — src/help/landing_help_lines_tests.rs::the_seven_landing_steps_in_order
- Group the verbs under the SPEC-cli 08 headings, folder new and push in the upkeep group, guard and backup out of the leaving group — src/help/help_groups_tests.rs::the_groups_are_agent_folder_landing_setup_with_the_spec_headings, src/help/help_groups_tests.rs::each_group_lists_its_verbs_in_the_spec_order, src/help/help_groups_tests.rs::the_three_folder_rows_have_the_spec_words_in_their_groups
- The join, help operator and help landing rows carry the SPEC-cli 08 lines — src/help/help_groups_tests.rs::join_and_the_two_flow_rows_have_the_spec_lines
- help folder prints the line of each of its three rows — src/help/verb_help_lines_tests.rs::folder_is_its_forms_its_three_lines_then_its_notes
- verb_rows lists every matching row in group order, or none for an unknown verb — src/help/verb_rows_tests.rs::verb_rows_finds_each_matching_row_in_group_order
- JSON help lists one entry for each printed verb row — src/help/help_report_tests.rs::a_verb_help_as_json_is_one_object_with_its_entry, tests/help_runs/main.rs::help_precedes_every_other_check
- help landing answers the landing flow, next ccwuji init, topic landing — src/help/help_asked_tests.rs::help_landing_is_the_landing_flow, src/help/help_report_tests.rs::the_landing_flow_is_done_and_next_is_init

## guard_refs_for

- The config's origin branch, integration branch and remote each land in their own LandRefs field — src/guard/guard_refs_for_tests.rs::guard_refs_for_gives_the_three_names_or_refuses_naming_the_absent_key[all set]
- An absent key is refused, `bad-config`, first line `<key> is not set in the Wuji config` — src/guard/guard_refs_for_tests.rs::guard_refs_for_gives_the_three_names_or_refuses_naming_the_absent_key[no origin_branch,no integration_branch,no remote]

## guard_state_report

- With a config that names no branches, both hooks Wuji's and guard.json present is `installed`, whatever branches guard.json names — src/guard/guard_state_report_tests.rs::a_config_naming_no_branches_is_judged_by_the_hooks_and_guard_json_alone[both hooks and guard.json]
- With a config that names no branches, a missing hook or guard.json is `not-installed`, with no line comparing guard.json to the config — src/guard/guard_state_report_tests.rs::a_config_naming_no_branches_is_judged_by_the_hooks_and_guard_json_alone[a hook missing,no guard.json]
