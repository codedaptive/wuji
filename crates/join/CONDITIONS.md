# join conditions

## absorb

- Record the actor, time, key and one move from the old request tip to the rewritten tip — src/absorbing/absorb_op_tests.rs::every_field_is_set["one move of the request ref"]
- Fold a replacement into the one commit that last touched its lines — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["one commit, a replacement"]
- Fold between two lines of the same commit into that commit — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion between two lines of one commit"]
- Leave edits that reach back before the base — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["a line from before the base"]
- Leave edits to lines the zone already holds — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["a line of a commit the zone holds"]
- Leave edits spanning two commits — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["lines of two commits"]
- Use the first line for a leading insertion — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion at the top beside one line"]
- Use the last line for a trailing insertion — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion at the end beside one line"]
- Leave an insertion with no adjacent line — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion into an empty file"]
- Leave an insertion between different origins — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion between two commits' lines"]
- Leave an insertion beside a base line — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion beside a line from before the base"]
- Leave an insertion between lines already in the zone — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an insertion between two lines the zone holds"]
- Report an unknown origin before mixed ownership — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an origin none outranks two commits"]
- Report zone ownership before mixed ownership — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["one the zone holds outranks two commits"]
- Report an unknown origin before zone ownership — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["an origin none outranks one the zone holds"]
- A later zone line still takes precedence over mixed ownership — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["one the zone holds outranks two commits after it"]
- Fold a deletion into the commit that owns the deleted lines — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["a deletion of lines of one commit"]
- Leave a held line with the why the caller passes — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why["a line of a commit the parent holds"]
- Consider individual hunks for two files — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["two files"]
- Consider individual hunks for two executable files — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["two executable files"]
- Leave a new file whole and report a new file — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a new file"]
- Leave a new executable file whole and report a new file — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a new executable file"]
- Leave a new link whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a new link"]
- Leave a new nested repository whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a new nested repository"]
- Leave a new folder whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a new folder"]
- Leave a deleted file whole and report a deleted file — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a deleted file"]
- Leave a deleted executable file whole and report a deleted file — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a deleted executable file"]
- Leave a deleted link whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a deleted link"]
- Leave a deleted nested repository whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a deleted nested repository"]
- Leave a deleted folder whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a deleted folder"]
- Leave a file made executable whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a file made executable"]
- Leave an executable file made plain whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["an executable file made plain"]
- Leave a file made a link whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a file made a link"]
- Leave a link made a file whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a link made a file"]
- Leave a link to a link whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a link to a link"]
- Leave a file made a folder whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a file made a folder"]
- Leave a folder to a folder whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a folder to a folder"]
- Leave a nested repository to a nested repository whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a nested repository to a nested repository"]
- Leave a nested repository made a file whole and report a changed file kind — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole["a nested repository made a file"]
- Keep the original bytes when no hunks apply — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_none_is_old
- Applying all selected changes yields the new bytes — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_all_is_new
- Applying only the first hunk leaves the second unchanged — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_first_of_two
- Applying only the second hunk leaves the first unchanged — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_second_of_two
- Remove only the deleted lines — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_deletion
- Append an insertion at end of file — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_insertion_at_end
- Preserve an unterminated final line — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_last_line_without_newline
- Include a newly added final newline — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_last_line_gains_newline
- Base lines have no request owner without later versions — src/absorbing/lines/line_origins_tests.rs::line_origins_no_versions_is_base
- Inserting lines leaves surviving base lines unowned — src/absorbing/lines/line_origins_tests.rs::line_origins_base_line_keeps_none
- Track each surviving line across successive versions — src/absorbing/lines/line_origins_tests.rs::line_origins_three_versions
- Give a replacement to its latest editor — src/absorbing/lines/line_origins_tests.rs::line_origins_replaced_line_takes_later_commit
- Discard deleted line origins — src/absorbing/lines/line_origins_tests.rs::line_origins_deleted_line_is_gone
- Attribute recreated lines to the recreating commit — src/absorbing/lines/line_origins_tests.rs::line_origins_deleted_then_recreated
- Keep numbered commit identities on both sides of an untouched base line — src/absorbing/lines/line_origins_tests.rs::line_origins_numbered_commits
- Report a replacement at its one-based new line — src/absorbing/lines/new_side_tests.rs::new_side_replace
- Report the new start and inserted line count — src/absorbing/lines/new_side_tests.rs::new_side_insertion
- Report deletion at the top as zero start and zero count — src/absorbing/lines/new_side_tests.rs::new_side_deletion_at_top
- Report an interior deletion after the preceding line with zero count — src/absorbing/lines/new_side_tests.rs::new_side_deletion_in_middle
- Matching trees pass verification — src/absorbing/mismatch_answer_tests.rs::only_differing_trees_answer_mismatch_with_their_paths["equal trees"]
- Return the paths that differ when the rewritten tree fails verification — src/absorbing/mismatch_answer_tests.rs::only_differing_trees_answer_mismatch_with_their_paths["trees that differ at two paths"]
- Allow text on both sides — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["plain text both sides"]
- Leave a file starting with NUL whole — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["a NUL at byte 0"]
- Reject NUL at the last byte of the 8000-byte sample — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["a NUL at byte 7999"]
- Ignore a NUL just beyond the sample — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["a NUL at byte 8000 only"]
- Check the folder bytes as well as the committed bytes — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["a NUL on the folder side only"]
- Treat two empty files as text — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text["two empty files"]
- Rewrite the three commits as a chain and report their folds — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op
- Leave an insertion between distinct owners without moving the request — tests/absorb/main.rs::absorb_leaves_insertion_between_different_commit_origins
- Retry without a conflicting earlier fix and fold the independent one — tests/absorb/main.rs::absorb_leaves_conflicting_earlier_fix_but_folds_another
- Return OwnMerge without moving either ref or logging — tests/absorb/main.rs::absorb_refuses_an_own_merge_without_moving_refs_or_logging
- Never rewrite a commit already held by the zone — tests/absorb/main.rs::absorb_does_not_fold_into_commits_already_in_zone
- Preserve the first commit’s message and author — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op[(&first, &rewritten_first, MESSAGES[0])]
- Preserve the second commit’s message and author — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op[(&second, &rewritten_second, MESSAGES[1])]
- Preserve the third commit’s message and author — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op[(&third, &to, MESSAGES[2])]
- Log a single operation for the entire rewrite — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op
- Return RequestMissing for an absent request — tests/absorb/main.rs::absorb_refuses_a_missing_request_or_zone_ref_without_logging["request"]
- Return ZoneMissing for an absent zone — tests/absorb/main.rs::absorb_refuses_a_missing_request_or_zone_ref_without_logging["zone"]
- Return a replay error for a parentless commit during rewrite — src/absorbing/absorb_tests.rs::absorb_refuses_a_parentless_home_during_rewrite
- Propagate Git failures during selection — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures["selection"]
- Propagate Git failures during planning — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures["planning"]
- Propagate a refused operation without reporting a successful fold — tests/absorb/main.rs::absorb_refused_by_the_op_log_moves_no_ref_and_logs_nothing

## absorb_checkout

- Fold a fix into an own commit the parent does not hold — tests/absorb/main.rs::absorb_checkout_folds_own_lines_and_leaves_lines_the_parent_holds
- Leave lines of a commit the parent holds with the parent-named why — tests/absorb/main.rs::absorb_checkout_folds_own_lines_and_leaves_lines_the_parent_holds
- Return ZoneMissing for an absent parent — tests/absorb/main.rs::absorb_checkout_refuses_a_missing_parent_or_branch_without_logging["parent"]
- Return RequestMissing for an absent branch — tests/absorb/main.rs::absorb_checkout_refuses_a_missing_parent_or_branch_without_logging["branch"]
- Read the parent before the branch — tests/absorb/main.rs::absorb_checkout_refuses_a_missing_parent_or_branch_without_logging["both"]
- Propagate Git failures during selection — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures["checkout selection"]
- Propagate Git failures during planning — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures["checkout planning"]

## check_restore_join_state

- Reject a non-resolve operation before reading state — src/restore_refusal_tests.rs::not_a_resolve_op_from_the_record_passes_through_before_any_read_or_step
- Reject corrupt recorded state before reading the file — src/restore_refusal_tests.rs::recorded_state_corrupt_from_the_record_passes_through_before_any_read_or_step
- Validate the supplied operation rather than another record — src/restore_refusal_tests.rs::the_record_decider_receives_the_op_passed
- Read the file once when the decision is Write — src/restore_refusal_tests.rs::the_state_file_is_read_exactly_once_for_each_step
- Read the file once when the decision is AlreadyRestored — src/restore_refusal_tests.rs::the_state_file_is_read_exactly_once_for_each_step
- Read the file once when the decision is StatePresent — src/restore_refusal_tests.rs::the_state_file_is_read_exactly_once_for_each_step
- Propagate StateRead without deciding a restore step — src/restore_refusal_tests.rs::a_state_read_error_passes_through_before_any_step
- Propagate StateCorrupt without deciding a restore step — src/restore_refusal_tests.rs::a_state_corrupt_error_passes_through_before_any_step
- Compare the recorded state against an absent file — src/restore_refusal_tests.rs::the_step_gets_the_state_read_as_existing_and_the_records_state_as_recorded
- Pass the state read from disk as the existing state — src/restore_refusal_tests.rs::the_step_gets_the_state_read_as_existing_and_the_records_state_as_recorded
- Name the file that blocks restoration — src/restore_refusal_tests.rs::state_present_is_refused_at_the_path_read
- Allow a restore that would write — src/restore_refusal_tests.rs::write_is_ok
- Allow a restore that would change nothing — src/restore_refusal_tests.rs::already_restored_is_ok
- An absent file permits writing — src/restore_state_step_tests.rs::no_file_is_write
- An exact match is already restored — src/restore_state_step_tests.rs::a_file_holding_the_recorded_state_is_already_restored
- Allow replacement of this resolve’s finished state — src/restore_state_step_tests.rs::the_undone_resolves_own_finished_state_is_write
- Allow replacement with only the final tip saved — src/restore_state_step_tests.rs::only_rebased_to_or_only_folder_tree_set_is_write
- Allow replacement with only the folder tree saved — src/restore_state_step_tests.rs::only_rebased_to_or_only_folder_tree_set_is_write
- Protect another pause with a different paused commit — src/restore_state_step_tests.rs::another_paused_join_is_state_present
- Protect another pause with a different files-written flag — src/restore_state_step_tests.rs::another_paused_join_is_state_present
- Protect another pause with a different request ref — src/restore_state_step_tests.rs::another_paused_join_is_state_present
- Protect another pause with a different path list — src/restore_state_step_tests.rs::another_paused_join_is_state_present
- Protect the finished state of a different join — src/restore_state_step_tests.rs::another_joins_finished_state_is_state_present
- Ignore stored resolutions only when the cleared state matches the record — src/restore_state_step_tests.rs::a_finished_state_holding_resolutions_is_write_for_the_undone_resolve_only
- Return Git when the folder’s git directory cannot be located — src/check_restore_join_state_tests.rs::missing_git_directory_is_a_git_error

## has_nothing_of_its_own

- Answer true when the tip's tree equals the base's tree and there are commits since the base — src/has_nothing_of_its_own_tests.rs::has_nothing_of_its_own_rows["same tree with commits"]
- Answer false when the trees are equal but there are no commits since the base — src/has_nothing_of_its_own_tests.rs::has_nothing_of_its_own_rows["same tree without commits"]
- Answer false when the trees differ and there are commits since the base — src/has_nothing_of_its_own_tests.rs::has_nothing_of_its_own_rows["different trees with commits"]
- Answer false when the trees differ and there are no commits since the base — src/has_nothing_of_its_own_tests.rs::has_nothing_of_its_own_rows["different trees without commits"]

## join_checkout_settling

- Move the parent forward from the base to the checkout tip when the parent stands at the base, leaving every other ref and recording no base values — src/join_checkout_settling_tests.rs::join_checkout_rows["parent at base"]
- Replay the checkout onto a moved parent, move only the checkout branch, answer the parent tip as the new base, and record base_before (the base given, no partners) and base_after (the parent tip, no partners) on the rebase op — src/join_checkout_settling_tests.rs::join_checkout_rows["parent moved"]
- Pause on a conflict listing its files without moving a ref — src/join_checkout_settling_tests.rs::join_checkout_rows["conflict"]
- Answer joined and move nothing when the parent already holds the checkout tip — src/join_checkout_settling_tests.rs::join_checkout_rows["repeat"]
- Refuse a checkout with nothing of its own without moving anything — src/join_checkout_settling_tests.rs::join_checkout_rows["nothing to join"]
- Name a missing parent ref — src/join_checkout_settling_tests.rs::join_checkout_errors["missing parent"]
- Name a missing checkout branch — src/join_checkout_settling_tests.rs::join_checkout_errors["missing branch"]
- Fast-forward the parent, then answer joined on a repeat, leaving the grandparent and a sibling unmoved — tests/checkout/main.rs::parent_at_base_fast_forwards_and_repeat_is_already_joined
- Rebase onto a moved parent, then fast-forward the parent on the next join, leaving the grandparent and a sibling unmoved — tests/checkout/main.rs::moved_parent_replays_checkout_then_fast_forwards_parent
- Start the replay at the later of the base and the merge base — tests/checkout/main.rs::replay_starts_at_the_later_merge_base
- Start the replay at a base later than the merge base, replaying only the checkout's commits after that base onto the parent, and record base_before (the base given) and base_after (the parent tip) on the rebase op — tests/checkout/main.rs::replay_starts_at_a_base_later_than_the_merge_base
- Finish a conflict with resolve on the parent tip, recording base_before (the base given) and base_after (the parent tip) on resolve's final op, then fast-forward the parent — tests/checkout/main.rs::conflict_resolves_on_parent_then_fast_forwards_parent

## Join::join_checkout

- Answer as join_checkout_settling with the log and file system Join holds (owner: wuji-api's "## JoinOps::join_checkout" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — tests/checkout/main.rs::moved_parent_replays_checkout_then_fast_forwards_parent

## join_on_base_with_origin_settling

- Return already joined before checking the empty request tree — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["a"]
- Refuse an empty partner-based request without moving anything — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["b"]
- Refuse an empty request when its recorded partner has entered the zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["b-dropped"]
- Refuse an empty request on an unchanged zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["c-still"]
- Refuse an empty request on a moved zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["c-moved"]
- Retain the joined answer when there are no commits since the base — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["keep"]
- Join onto the unchanged zone when no commits follow the partner merge — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["no-commits-on-partners"]
- Return already joined with a partner record — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["a"]
- Refuse an empty partner-based request without moving anything — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["b"]
- Refuse an empty request when its recorded partner has entered the zone — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["b-dropped"]
- Return already joined without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["a"]
- Refuse an empty request on an unchanged zone without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["c-still"]
- Refuse an empty request on a moved zone without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["c-moved"]

- Already joined takes priority over replay — src/decide_base_join_tests.rs::decides_each_rule_in_order["in zone, base unchanged"]
- Already joined takes priority over a moved zone — src/decide_base_join_tests.rs::decides_each_rule_in_order["in zone, zone moved"]
- Replay onto the zone with one unchanged partner — src/decide_base_join_tests.rs::decides_each_rule_in_order["unchanged, one partner"]
- Replay onto the zone with two unchanged partners — src/decide_base_join_tests.rs::decides_each_rule_in_order["unchanged, two partners"]
- Replay onto the zone with an unchanged request partner — src/decide_base_join_tests.rs::decides_each_rule_in_order["unchanged, request partner"]
- Rebuild the merge after the zone moves — src/decide_base_join_tests.rs::decides_each_rule_in_order["zone moved"]
- Rebuild when one partner moves — src/decide_base_join_tests.rs::decides_each_rule_in_order["one partner moved"]
- Replay onto the zone when the same partners are named in another order — src/decide_base_join_tests.rs::decides_each_rule_in_order["reordered, unchanged"]
- Rebuild when the partners are named in another order and one has moved — src/decide_base_join_tests.rs::decides_each_rule_in_order["reordered, one partner moved"]
- Rebuild when adding a partner to a two-partner record — src/decide_base_join_tests.rs::decides_each_rule_in_order["partner added to two-partner record"]
- Rebuild when a partner appears a different number of times than recorded — src/decide_base_join_tests.rs::decides_each_rule_in_order["duplicate counts differ"]
- Rebuild when the base parents follow the caller's order instead of the record's — src/decide_base_join_tests.rs::decides_each_rule_in_order["parents in caller order"]
- Rebuild a single-parent base with partners — src/decide_base_join_tests.rs::decides_each_rule_in_order["base with a single parent"]
- Rebuild when the partner request changes even at the same tip — src/decide_base_join_tests.rs::decides_each_rule_in_order["request partner's request differs"]
- Rebuild when a recorded partner drops out — src/decide_base_join_tests.rs::decides_each_rule_in_order["recorded partner dropped"]
- Rebuild when adding a partner to a plain base — src/decide_base_join_tests.rs::decides_each_rule_in_order["partner added to a plain record"]
- Record the zone move before the request move with both original tips — src/zone_request_op_tests.rs::every_field_is_set_with_the_zone_move_first
- Move only the request when the zone already equals the result — src/zone_request_op_tests.rs::zone_already_at_to_moves_only_the_request
- Distinct operation IDs give distinct combined move keys — src/zone_request_op_tests.rs::calls_differing_only_in_op_id_have_different_keys
- Use recorded partners when names are empty and tips unchanged — tests/partner_base/empty_names.rs::empty_names_join_unchanged_recorded_partners
- Refresh moved recorded partners even when names are empty — tests/partner_base/empty_names.rs::empty_names_rebase_with_moved_recorded_partner
- Join to the zone with no remerge when names come in another order, and record the base before with partners in record order — tests/partner_base/partner_order.rs::partner_order_reordered_names_zone_join
- Remerge with the record's partners first in record order, then new ones in caller order — tests/partner_base/partner_remerge_order.rs::partner_remerge_order_keeps_record_order
- Join own commits to an unchanged zone and move both refs in one operation — tests/partner_base/main.rs::unchanged_base_joins_own_commits_to_zone_in_one_operation
- Rebase onto the rebuilt base after a partner moves — tests/partner_base/main.rs::moved_partner_rebases_or_refuses_conflicting_partners[false]
- Return PartnersConflicted with the zone and paths without moving refs — tests/partner_base/main.rs::moved_partner_rebases_or_refuses_conflicting_partners[true]
- Pause a conflicting replay on the rebuilt partner base — tests/partner_base/main.rs::moved_partner_replay_conflict_resolves_with_new_base
- Drop a set partner that holds own work and is in the zone from the base — tests/partner_base/set_partners.rs::set_partner_holding_own_work_and_in_the_zone_is_dropped_from_the_base
- Remerge a set request its resolve left on the next named join, and keep the partners at that pause's resolve — tests/partner_base/set_partners.rs::set_request_left_by_its_resolve_remerges_and_its_next_resolve_keeps_the_partners
- Join only the request's own diff onto the zone, sole parent the zone tip, when its set partner is unmoved — tests/partner_base/set_partners.rs::set_request_partner_unmoved_join_takes_only_own_diff_onto_the_zone
- Pause a conflicting replay of an unchanged base onto the zone tip without moving a ref — tests/partner_base/main.rs::unchanged_base_resolve_conflicting_on_the_rebuilt_merge_leaves_the_partners
- Without partners return the plain fast-forward answer — tests/partner_base/main.rs::no_partners_returns_the_plain_join_fast_forward_answer
- Report the substitution of a zone for a partner holding own work and retain every commit — tests/partner_base/partner_side.rs::join_with_own_work_in_partner_keeps_every_commit
- Add a named partner to a plain recorded base — tests/partner_base/partner_side.rs::join_with_adds_partner_to_plain_record
- Record both bases after a partner rebase — tests/partner_base/recorded_base.rs::partner_rebase_records_bases
- Record both bases after a plain rebase with a known base — tests/partner_base/recorded_base.rs::plain_rebase_records_bases
- Record both bases after a combined move — tests/partner_base/recorded_base.rs::zone_join_records_bases
- Use the zone receipt when rebuilding a moved partner and list the settled path — tests/receipts/partners.rs::join_on_base_with_origin_settling_remerges_moved_partner
- Exclude origin commits and replay only request work — tests/replay_origin/main.rs::join_on_base_with_origin_settling_replays_only_request_commits
- Do not replay published zone work below the recorded base — tests/replay_range/main.rs::published_zone_commits_below_record_base_are_not_replayed
- Do not replay fast-forwarded work a second time — tests/replay_range/main.rs::fast_forwarded_request_commits_are_not_replayed_twice
- Use the merge base when the recorded base is unrelated — tests/replay_range/main.rs::unrelated_record_base_falls_back_to_merge_base
- Write a compact base followed by an empty partner list — src/encode_request_base_tests.rs::encode_request_base_writes_base_then_partners_with_no_whitespace["no partners"]
- Write partners in order and escape zone names — src/encode_request_base_tests.rs::encode_request_base_writes_base_then_partners_with_no_whitespace["two partners in order, a zone name escaped"]
- Escape a partner request between its zone and tip — src/encode_request_base_tests.rs::encode_request_base_writes_base_then_partners_with_no_whitespace["a request partner, its request between zone and tip and escaped, beside a zone partner"]
- Name a missing zone before reading partner sides — src/join_on_base_with_origin_settling_tests.rs::join_on_base_errors["missing zone"]
- Name a missing request on the partner path — src/join_on_base_with_origin_settling_tests.rs::join_on_base_errors["missing request"]
- Propagate failures reading the recorded base commit — src/join_on_base_with_origin_settling_tests.rs::join_on_base_errors["recorded base read failure"]

## join_settling

- Equal tips are already joined — src/decide_join_tests.rs::equal_tips_are_joined
- A request at the fork is already in the zone — src/decide_join_tests.rs::fork_at_the_request_tip_with_the_zone_ahead_is_joined
- A zone at the fork fast-forwards to the request — src/decide_join_tests.rs::fork_at_the_zone_tip_fast_forwards_from_zone_tip_to_request_tip
- Replay from a distinct fork onto the zone — src/decide_join_tests.rs::fork_elsewhere_replays_from_the_fork_onto_the_zone_tip
- Return Unrelated when there is no fork — src/decide_join_tests.rs::no_fork_is_unrelated
- A clean replay rebases from the original request tip — src/after_replay_tests.rs::clean_rebases_from_the_request_tip_to_the_new_tip
- Carry all replay conflict fields into the pause — src/after_replay_tests.rs::conflicted_pauses_with_every_field_carried_over
- Write state as one ordered object with a trailing newline — src/state_codec/encode_join_state_tests.rs::full_state_is_one_object_in_key_order_with_a_trailing_newline
- Write empty remaining and path lists as arrays — src/state_codec/encode_join_state_tests.rs::empty_remaining_files_and_all_files_are_empty_arrays
- End plain finished state with the written flag, new tip and folder tree — src/state_codec/encode_join_state_tests.rs::files_written_true_a_rebased_tip_and_a_folder_tree_end_the_object
- Escape quotes, backslashes and control characters in paths — src/state_codec/encode_join_state_tests.rs::path_with_quote_backslash_newline_and_control_chars_is_escaped
- Write non-ASCII path text unchanged — src/state_codec/encode_join_state_tests.rs::non_ascii_path_is_written_as_is
- Name the first non-UTF-8 path refused — src/state_codec/encode_join_state_tests.rs::first_non_utf8_path_is_refused_naming_it
- Refuse a non-UTF-8 path even when only in all_files — src/state_codec/encode_join_state_tests.rs::a_non_utf8_path_only_in_all_files_is_refused_naming_it
- Record the fast-forward key, actor, time and zone move — src/fast_forward_op_tests.rs::every_field_is_set
- Include the operation ID in the fast-forward key — src/fast_forward_op_tests.rs::calls_differing_only_in_op_id_have_different_keys
- Record the rebase key, actor, time and request move — src/rebase_op_tests.rs::every_field_is_set
- Include the operation ID in the rebase key — src/rebase_op_tests.rs::calls_differing_only_in_op_id_have_different_keys
- Accept a completed operation — src/op_applied_tests.rs::done_is_success
- Return OpRepeated with the completed record on repetition — src/op_applied_tests.rs::repeated_is_refused_with_the_done_record
- Return OpFailed with the failed record — src/op_applied_tests.rs::failed_is_refused_with_its_record
- Propagate a protected ref refusal as Oplog — src/op_applied_tests.rs::protected_refusal_is_oplog
- Save a linked join conflict in the linked worktree’s own git directory — tests/real_join.rs::linked_join_conflict_is_saved_in_the_linked_git_dir
- Do not invent a recorded base for a plain join — tests/partner_base/recorded_base.rs::plain_join_without_known_base_is_not_recorded
- A plain rebase carries no values on intent or completion — tests/real_join.rs::a_plain_join_rebase_op_carries_no_values
- Take the running receipt and report it on rebase — tests/receipts/main.rs::join_settling_rewrites
- Keep both requests’ independent files through the subsequent fast-forward — tests/receipts/main.rs::join_settling_rewrites
- Without a match leave the receipt conflicted — tests/receipts/main.rs::join_settling_no_match
- Report settled receipts while leaving unrelated conflicts paused — tests/receipts/main.rs::join_settling_leaves_other_conflict
- Fast-forward only the zone — tests/replay.rs::join_fast_forwards_only_the_zone_and_repeat_is_joined_without_another_op
- When the zone diverges move only the request and stop — tests/replay.rs::join_rebases_a_moved_zone_and_stops_with_only_the_request_ref_moved
- Report conflicted paths and write the exact pause without moving refs — tests/replay.rs::join_conflict_lists_files_writes_exact_resolve_state_and_moves_no_ref
- A repeat reports Joined without another operation — tests/replay.rs::join_fast_forwards_only_the_zone_and_repeat_is_joined_without_another_op
- Name a missing zone without writing history — tests/replay.rs::join_missing_zone_or_request_is_named_without_history[true]
- Name a missing request without writing history — tests/replay.rs::join_missing_zone_or_request_is_named_without_history[false]
- Propagate a Git failure finding the fork — src/join_settling_tests.rs::join_settling_errors["fork failure"]
- Report StateWrite naming wuji-join.json when the pause cannot be written — src/join_settling_tests.rs::join_settling_errors["pause write failure"]

## kept_partner_merge

- Answer the resolved base's commit when it has partners and none were left — src/kept_partner_merge_tests.rs::kept_partner_merge_rows["partners and none left"]
- Answer none when it has no partners and none were left — src/kept_partner_merge_tests.rs::kept_partner_merge_rows["no partners and none left"]
- Answer none when it has partners but some were left — src/kept_partner_merge_tests.rs::kept_partner_merge_rows["partners and some left"]
- Answer none when it has no partners and some were left — src/kept_partner_merge_tests.rs::kept_partner_merge_rows["no partners and some left"]

## make_partner_merge_settling

- Settle a later receipt from the zone and retain other conflicts — src/merge_partner_in_tests.rs::later_conflict_takes_receipts_from_the_zone_and_leaves_other_conflicts
- Identical inputs give the same partner merge — tests/partner_base/main.rs::partner_merge_is_deterministic_and_omits_ancestors
- Omit zone ancestors and order the final parents zone first then retained partners — tests/partner_base/main.rs::partner_merge_is_deterministic_and_omits_ancestors
- Report the conflicting partner and files without moving refs or writing state — tests/partner_base/main.rs::partner_merge_conflict_refuses_without_moving_refs_or_writing_state
- Keep the zone receipt when merging p1 then p2 — tests/receipts/partners.rs::make_partner_merge_zone_then_p1_p2
- Keep the zone receipt when merging p2 then p1 — tests/receipts/partners.rs::make_partner_merge_zone_then_p2_p1
- Restore the zone receipt on a later conflict even after a clean first merge — tests/receipts/partners.rs::make_partner_merge_restores_zone_after_clean_first_partner
- Reject a missing zone tip before inspecting partners — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases["missing zone"]
- Return the zone tip unchanged when the partner list is empty — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases["empty partners"]
- Propagate a failed partner ancestry check — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases["ancestry failure"]
- Propagate a failed commit write — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases["commit failure"]

## marked_lines

- Return one-based opening, separator and closing lines — src/marked_lines_tests.rs::two_way_conflict_marks_its_three_marker_lines
- Include the diff3 base marker inside a conflict — src/marked_lines_tests.rs::diff3_conflict_marks_the_base_marker_too
- Accept bare markers at end of line — src/marked_lines_tests.rs::bare_markers_with_nothing_after_them_are_marked
- Ignore one trailing carriage return — src/marked_lines_tests.rs::crlf_lines_are_marked_as_their_lf_forms
- Ignore separators and base markers outside conflicts — src/marked_lines_tests.rs::separator_and_base_lines_outside_a_conflict_are_not_marked["outside conflict"]
- Reject labels not separated by a space — src/marked_lines_tests.rs::markers_without_a_space_are_not_marked
- Ignore indented marker runs — src/marked_lines_tests.rs::markers_without_a_space_are_not_marked
- Ignore runs shorter than seven — src/marked_lines_tests.rs::six_char_markers_and_padded_separators_are_not_marked
- Recognize ten-character runs — src/marked_lines_tests.rs::ten_char_markers_are_marked
- Return no lines for clean bytes — src/marked_lines_tests.rs::clean_file_has_no_marked_lines
- Return no lines for empty input — src/marked_lines_tests.rs::clean_file_has_no_marked_lines
- Check bytes even when they are not UTF-8 — src/marked_lines_tests.rs::bytes_that_are_not_utf8_are_checked
- Reject a padded separator — src/marked_lines_tests.rs::six_char_markers_and_padded_separators_are_not_marked
- Recognize a closing marker even without a preceding opening marker — src/marked_lines_tests.rs::separator_and_base_lines_outside_a_conflict_are_not_marked["closing without opening"]

## overlap

- No requests give no pairs — src/pair_overlaps_tests.rs::no_requests_give_no_pairs
- One request gives no pair — src/pair_overlaps_tests.rs::one_request_gives_no_pairs
- Disjoint changes give no pairs — src/pair_overlaps_tests.rs::two_disjoint_requests_give_no_pairs
- Return one pair with the shared path — src/pair_overlaps_tests.rs::two_requests_sharing_one_path_give_one_pair_with_that_path
- Exclude the non-overlapping third request — src/pair_overlaps_tests.rs::of_three_requests_only_the_overlapping_pair_is_listed
- Emit all three pairs in name order for a shared path — src/pair_overlaps_tests.rs::a_path_changed_by_all_three_gives_three_pairs_in_name_order
- Exclude requests without changed paths — src/pair_overlaps_tests.rs::a_request_with_no_changed_files_never_appears
- Sort shared paths and remove duplicates — src/pair_overlaps_tests.rs::shared_paths_come_out_ascending_and_each_once
- Order a slash before a dash — src/pair_overlaps_tests.rs::a_slash_path_comes_before_a_dash_path_in_path_order
- Order pair members by name even for reversed input — src/pair_overlaps_tests.rs::input_in_reverse_name_order_gives_the_same_pairs_first_before_second
- Combine repeated names and never pair them with themselves — src/pair_overlaps_tests.rs::a_repeated_name_is_merged_and_never_paired_with_itself
- Keep the same pair order for input order 0, 1, 2, 3 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same pair order for input order 3, 2, 1, 0 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same pair order for input order 1, 3, 0, 2 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same pair order for input order 2, 0, 3, 1 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same pair order for input order 3, 0, 2, 1 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same pair order for input order 1, 2, 3, 0 — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Return every same-path pair with exact paths independent of request order — tests/overlap/mod.rs::every_same_path_pair_names_the_requests_and_exact_paths_independent_of_input_order
- Compare each request to its own base — tests/overlap/mod.rs::disjoint_requests_use_each_callers_base_and_empty_or_unchanged_requests_add_no_pair
- Use the supplied snapshot tip rather than the branch tip — tests/overlap/mod.rs::supplied_snapshot_commit_finds_unsaved_overlap_while_request_branch_tip_does_not
- Match both ends of a rename including spaces and newlines — tests/overlap/mod.rs::a_rename_overlaps_both_its_old_and_new_path_including_spaces_and_newlines
- Preserve refs, dirty index, work files and repository files across repeats — tests/overlap/mod.rs::overlap_and_repeat_preserve_all_refs_dirty_index_work_files_and_repository_files
- Return Git instead of partial results for a missing base — tests/overlap/mod.rs::missing_base_and_missing_tip_are_typed_git_refusals_not_partial_overlap_answers
- Return Git instead of partial results for a missing tip — tests/overlap/mod.rs::missing_base_and_missing_tip_are_typed_git_refusals_not_partial_overlap_answers

## overlap_for

- Return the named pair with its shared path — src/pair_overlaps_for_tests.rs::one_overlap_gives_that_pair_with_the_shared_path
- Return no pair for disjoint paths — src/pair_overlaps_for_tests.rs::no_overlap_gives_no_pairs
- Place the named request first when it sorts first — src/pair_overlaps_for_tests.rs::a_named_request_sorting_first_is_the_first_of_its_pair
- Place the named request second when it sorts second — src/pair_overlaps_for_tests.rs::a_named_request_sorting_second_is_the_second_of_its_pair
- Return only the named request’s pairs in order — src/pair_overlaps_for_tests.rs::several_others_give_only_the_named_requests_pairs_in_order
- Combine repeated entries for the named request — src/pair_overlaps_for_tests.rs::repeated_entries_of_the_named_request_are_merged
- Combine repeated entries for another request into one pair — src/pair_overlaps_for_tests.rs::repeated_entries_of_another_request_are_merged_into_one_pair
- An unknown name gives no pairs — src/pair_overlaps_for_tests.rs::a_name_not_among_the_requests_gives_no_pairs
- Empty input gives no pairs — src/pair_overlaps_for_tests.rs::no_requests_give_no_pairs
- A named request without changes gives no pairs — src/pair_overlaps_for_tests.rs::a_named_request_with_no_changed_files_gives_no_pairs
- Exclude unchanged peers — src/pair_overlaps_for_tests.rs::another_request_with_no_changed_files_never_appears
- Return distinct shared paths in path order with slash before dash — src/pair_overlaps_for_tests.rs::shared_paths_come_out_once_each_in_path_order_slash_before_dash
- Keep the same named pairs for input order 0, 1, 2, 3, 4 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same named pairs for input order 4, 3, 2, 1, 0 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same named pairs for input order 1, 3, 0, 4, 2 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same named pairs for input order 2, 4, 3, 1, 0 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same named pairs for input order 3, 0, 4, 2, 1 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Keep the same named pairs for input order 1, 2, 4, 0, 3 — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Match filtering all pairs by name with an unchanged peer — src/pair_overlaps_for_tests.rs::the_answer_is_pair_overlaps_filtered_to_the_named_request
- Match filtering all pairs by name with a repeated peer — src/pair_overlaps_for_tests.rs::the_answer_is_pair_overlaps_filtered_to_the_named_request
- Match filtering all pairs by name with slash and dash paths — src/pair_overlaps_for_tests.rs::the_answer_is_pair_overlaps_filtered_to_the_named_request
- Propagate the first failed changed-files lookup even for an unselected request — src/overlap_for_tests.rs::failed_lookup_for_an_unselected_request_is_reported

## cut_partner_side

- Keep the named request tip even after its zone advances — src/cut_partner_side_tests.rs::named_side_never_follows_the_zone_past_the_request
- Accept a pin reachable from the exact zone — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["zone/a"]
- Accept a pin reachable from a request in that zone — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["req/a/r"]
- Reject a longer zone name sharing the prefix — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["req/aa/r"]
- Reject another zone — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["zone/b"]
- Reject a nested request suffix — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["req/a/r/extra"]
- Reject a branch outside the request namespace — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch["try/a/r"]
- Return no side when the pin does not resolve — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch
- Return no side without asking git for a ref name, HEAD, or abbreviated pin — src/cut_partner_side_tests.rs::cut_partner_side_answers_none_for_invalid_and_unknown_pins
- Return no side for an unknown full 64-hex pin — src/cut_partner_side_tests.rs::cut_partner_side_answers_none_for_invalid_and_unknown_pins
- Report ZoneMissing for an unpinned missing zone — src/cut_partner_side_tests.rs::cut_partner_side_names_an_unpinned_missing_zone
- Propagate failures listing request refs — src/cut_partner_side_tests.rs::cut_partner_side_propagates_a_request_ref_listing_failure

## partner_side

- Use the zone for a missing branch — src/decide_partner_side_tests.rs::decides_each_rule_in_order["branch gone"]
- A missing branch outranks unreadable trailers — src/decide_partner_side_tests.rs::decides_each_rule_in_order["branch gone, unreadable"]
- Use the zone for an already joined branch — src/decide_partner_side_tests.rs::decides_each_rule_in_order["zone holds the branch tip"]
- Already joined outranks own work — src/decide_partner_side_tests.rs::decides_each_rule_in_order["zone holds the branch tip, own work"]
- Already joined outranks unreadable trailers — src/decide_partner_side_tests.rs::decides_each_rule_in_order["zone holds the branch tip, unreadable"]
- Use the zone when both trailers identify the joining request — src/decide_partner_side_tests.rs::decides_each_rule_in_order["own work"]
- Own work outranks unreadable trailers — src/decide_partner_side_tests.rs::decides_each_rule_in_order["own work and unreadable"]
- Use the zone for unreadable trailers — src/decide_partner_side_tests.rs::decides_each_rule_in_order["unreadable alone"]
- Unreadable trailers still block a branch with other work — src/decide_partner_side_tests.rs::decides_each_rule_in_order["unreadable beside another request's work"]
- Keep another request’s work — src/decide_partner_side_tests.rs::decides_each_rule_in_order["another request's work"]
- Keep a same-named request in another zone — src/decide_partner_side_tests.rs::decides_each_rule_in_order["another zone's request"]
- A request trailer alone does not establish ownership — src/decide_partner_side_tests.rs::decides_each_rule_in_order["request trailer alone"]
- Keep a branch with no trailers — src/decide_partner_side_tests.rs::decides_each_rule_in_order["no trailers"]
- Use the request branch tip for a live partner — tests/partner_base/partner_side.rs::request_branch_tip
- Report joined or gone when the branch disappears — tests/partner_base/partner_side.rs::request_branch_gone
- Report joined or gone when the zone holds its tip — tests/partner_base/partner_side.rs::request_branch_joined
- Explain the zone substitution for own work — tests/partner_base/partner_side.rs::request_branch_holds_own_work
- At cut keep a branch containing own work — tests/partner_base/partner_side.rs::cut_does_not_apply_own_work_rule
- Explain the zone substitution for malformed trailers — tests/partner_base/partner_side.rs::request_branch_unreadable
- At cut keep a branch with unreadable trailers — tests/partner_base/partner_side.rs::cut_does_not_apply_unreadable_rule
- Use the zone tip for a zone partner — tests/partner_base/partner_side.rs::zone_partner_tip
- Name a missing partner zone — src/partner_side_tests.rs::partner_side_names_a_missing_zone
- Propagate a Git error reading trailers rather than treating it as a malformed change ID — src/partner_side_tests.rs::partner_side_propagates_a_trailer_read_failure

## join_state_path

- Look for wuji-join.json inside the absolute git directory — src/join_state_path_tests.rs::absolute_git_dir_gets_wuji_join_json_inside_it
- Preserve a relative git directory — src/join_state_path_tests.rs::relative_git_dir_stays_relative
- Use the linked worktree’s own state file — src/join_state_path_tests.rs::linked_worktree_git_dir_gets_its_own_file

## paused_join

- Return None for a missing state file — tests/paused_join.rs::no_state_file_answers_none
- Return the paused commit and current round’s files — tests/paused_join.rs::a_valid_state_answers_its_commit_and_this_rounds_files
- Report StateCorrupt and keep malformed state — tests/paused_join.rs::a_corrupt_state_is_state_corrupt_and_kept
- Report StateRead for non-UTF-8 state — tests/paused_join.rs::a_non_utf8_state_is_state_read
- Report StateRead for a directory in place of the file — tests/paused_join.rs::a_directory_in_place_of_the_state_is_state_read
- Distinguish the paused commit from a later request tip — tests/real_join.rs::paused_join_answers_the_paused_commit_and_the_later_request_tip
- Read the pause produced by a real join — tests/real_join.rs::a_join_paused_on_a_conflict_is_answered_by_paused_join
- Decode every field of a complete state — src/state_codec/decode_join_state_tests.rs::hand_written_text_reads_into_every_field
- Accept empty lists, false and null fields — src/state_codec/decode_join_state_tests.rs::empty_arrays_false_and_null_read_back
- Accept state without its trailing newline — src/state_codec/decode_join_state_tests.rs::the_trailing_newline_is_optional
- Reject reordered keys — src/state_codec/decode_join_state_tests.rs::keys_out_of_order_are_refused
- Reject a missing tree — src/state_codec/decode_join_state_tests.rs::a_missing_key_is_refused
- Require all_files — src/state_codec/decode_join_state_tests.rs::a_text_missing_all_files_is_refused
- Require folder_tree — src/state_codec/decode_join_state_tests.rs::a_text_missing_folder_tree_is_refused
- Reject a malformed folder tree ID — src/state_codec/decode_join_state_tests.rs::a_folder_tree_that_is_not_an_object_id_is_refused
- Reject a short object ID — src/state_codec/decode_join_state_tests.rs::a_bad_object_id_is_refused
- Require rebased_to — src/state_codec/decode_join_state_tests.rs::a_missing_key_is_refused
- Reject upper-case object IDs — src/state_codec/decode_join_state_tests.rs::a_bad_object_id_is_refused
- Reject trailing space — src/state_codec/decode_join_state_tests.rs::trailing_junk_is_refused
- Reject a second newline — src/state_codec/decode_join_state_tests.rs::trailing_junk_is_refused
- Reject trailing text — src/state_codec/decode_join_state_tests.rs::trailing_junk_is_refused
- Reject a second object — src/state_codec/decode_join_state_tests.rs::trailing_junk_is_refused
- Reject a quoted Boolean — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject a numeric flag — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject a null flag — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject capitalized true — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject truncated true — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject an absent flag value — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject whitespace between a key and its value — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Reject a trailing array comma — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Reject a leading array comma — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Reject stray array whitespace — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Reject an unterminated array — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Require an array rather than one path — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Reject adjacent strings without a comma — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Decode escaped slashes, Unicode and surrogate pairs — src/state_codec/decode_join_state_tests.rs::escapes_encode_join_state_never_writes_are_read_as_json
- Explain an unknown string escape — src/state_codec/decode_join_state_tests.rs::a_string_that_cannot_be_read_is_refused_saying_why
- Identify the starting byte of an unfinished string — src/state_codec/decode_join_state_tests.rs::a_string_that_cannot_be_read_is_refused_saying_why
- Read state without base keys as no base — src/state_codec/decode_join_state_tests.rs::the_base_keys_read_into_the_base_and_their_absence_into_none[old.to_string()]
- Keep partner order and unescape zone names — src/state_codec/decode_join_state_tests.rs::the_base_keys_read_into_the_base_and_their_absence_into_none[two]
- Decode a named request partner — src/state_codec/decode_join_state_tests.rs::the_base_keys_read_into_the_base_and_their_absence_into_none[request]
- Allow a base without partners — src/state_codec/decode_join_state_tests.rs::the_base_keys_read_into_the_base_and_their_absence_into_none[none]
- Name the failing byte for a truncated base key — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte[",\"bas".to_string()]
- Name the failing byte for partners before base — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte[format!(",\"partners\":[],\"base\":{base_hex}")]
- Name the failing byte for tip before zone — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte[format!(",\"base\":{base_hex},\"partners\":[{{\"tip\":{base_hex},\"zone\":\"docs\"}}]")]
- Name the failing byte for a missing partner tip — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte[format!(",\"base\":{base_hex},\"partners\":[{{\"zone\":\"docs\"}}]")]
- Name the failing byte for an unexpected key — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte[format!(",\"base\":{base_hex},\"partners\":[],\"extra\":1")]
- Round-trip no current base with no prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip no current base with a plain prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip no current base with a prior request partner — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a plain base with no prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a plain base with a plain prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a plain base with a prior request partner — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip zone partners with no prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip zone partners with a plain prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip zone partners with a prior request partner — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a request partner with no prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a request partner with a plain prior base — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Round-trip a request partner with a prior request partner — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Read the prior base after current base keys — src/state_codec/decode_join_state_tests.rs::the_base_before_keys_read_after_the_base_keys_or_alone_and_are_refused_before_them[format!("{base_keys}{before_keys}")]
- Read a prior base alone — src/state_codec/decode_join_state_tests.rs::the_base_before_keys_read_after_the_base_keys_or_alone_and_are_refused_before_them[before_keys.to_string()]
- Reject the prior base before the current base — src/state_codec/decode_join_state_tests.rs::the_base_before_keys_read_after_the_base_keys_or_alone_and_are_refused_before_them
- Read resolution pairs without bases — src/state_codec/decode_join_state_tests.rs::the_resolutions_key_reads_into_the_list_and_its_absence_into_none[list.to_string()]
- Read resolution pairs after the prior base — src/state_codec/decode_join_state_tests.rs::the_resolutions_key_reads_into_the_list_and_its_absence_into_none[format!("{before_keys}{list}")]
- An omitted list after a base means no resolutions — src/state_codec/decode_join_state_tests.rs::the_resolutions_key_reads_into_the_list_and_its_absence_into_none[before_keys.to_string()]
- No optional fields means no resolutions — src/state_codec/decode_join_state_tests.rs::the_resolutions_key_reads_into_the_list_and_its_absence_into_none[String::new()]
- Round-trip a single first-time resolution — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_with_resolutions_reads_back_to_the_state
- Round-trip multiple resolutions with escaped keys and long IDs — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_with_resolutions_reads_back_to_the_state
- Reject an empty resolutions array — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject an empty resolution — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject a key without values — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject an empty key — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject a missing after value — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject an invalid before value and identify the key — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject an extra value — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject an uppercase after ID — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject a trailing resolution comma — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject a numeric entry — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject a non-array resolution list — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Reject base keys after the resolution list — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused

## put_back_resolutions

- Leave an already absent key alone — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["no before, no entry"]
- Remove an entry created by this operation — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["no before, entry holds after"]
- Keep a later replacement for a new entry — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["no before, entry holds another"]
- Leave an already restored entry alone — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before, entry holds before"]
- Replace the recorded after blob with its predecessor — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before, entry holds after"]
- Keep an unrelated later blob — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before, entry holds another"]
- Keep a later deletion — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before, no entry"]
- Do nothing when before, after and current agree — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before is after, entry holds it"]
- Keep a deletion even if before equaled after — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now["before is after, no entry"]
- Decode a pair of SHA-1 IDs — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Decode none as no previous blob — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Decode a pair of SHA-256 IDs — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Decode a new SHA-256 entry — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Accept different ID lengths in a pair — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Read a hand-written resolution value as a key and two blob positions — src/resolution/decode_resolution_value_tests.rs::a_hand_written_value_reads_into_the_pair
- Read a hand-written none as an absent prior blob — src/resolution/decode_resolution_value_tests.rs::a_hand_written_value_reads_into_the_pair
- Name the corrupt resolution for an empty key — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution ", good.clone())]
- Name the corrupt resolution for a key containing spaces — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution a b", good.clone())]
- Name the corrupt resolution for a lone blob — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", TWO.to_string())]
- Name the corrupt resolution for a doubled separator — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("{ONE}  {TWO}"))]
- Name the corrupt resolution for a third blob — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("{ONE} {TWO} {TWO}"))]
- Name the corrupt resolution for leading space — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!(" {ONE} {TWO}"))]
- Name the corrupt resolution for trailing space — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("{ONE} {TWO} "))]
- Name the corrupt resolution for uppercase NONE — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("NONE {TWO}"))]
- Name the corrupt resolution for a short before ID — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("abc {TWO}"))]
- Name the corrupt resolution for none as the after value — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("{ONE} none"))]
- Name the corrupt resolution for an uppercase after ID — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", format!("{ONE} {}", "A".repeat(40)))]
- Name the corrupt resolution for an empty pair — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value[("resolution k", String::new())]
- Ignore the unrelated value join_state — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Ignore the unrelated value base_after — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Ignore the unrelated value resolution — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Ignore the unrelated value resolutions k — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Ignore the unrelated value Resolution k — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Return no pairs for an empty record — src/resolution/resolution_pairs_of_tests.rs::resolution_pairs_of_decodes_every_resolution_value_in_order["no values"]
- Ignore unrelated operation values — src/resolution/resolution_pairs_of_tests.rs::resolution_pairs_of_decodes_every_resolution_value_in_order["only other values"]
- Decode resolution values in record order — src/resolution/resolution_pairs_of_tests.rs::resolution_pairs_of_decodes_every_resolution_value_in_order["two good values"]
- Name the operation and bad key even after a valid pair — src/resolution/resolution_pairs_of_tests.rs::resolution_pairs_of_decodes_every_resolution_value_in_order
- Remove a newly recorded entry and do nothing on repeat — tests/resolution/put_back.rs::put_back_resolutions_restores_or_keeps_entries_and_repeats["absent"]
- Restore the previous blob and do nothing on repeat — tests/resolution/put_back.rs::put_back_resolutions_restores_or_keeps_entries_and_repeats["previous"]
- Report a later value as kept — tests/resolution/put_back.rs::put_back_resolutions_restores_or_keeps_entries_and_repeats["later"]
- Put back both rounds’ resolutions in recorded order — tests/resolution/put_back.rs::two_resolve_rounds_record_in_order_and_put_back_both
- Leave both entries absent after undoing their creation — tests/resolution/put_back.rs::two_resolve_rounds_record_in_order_and_put_back_both
- Report StateWrite for a removal failure other than not found — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance["remove failure"]
- Treat a concurrent disappearance during removal as put back — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance["disappeared"]
- Report StateWrite when restoring a previous entry fails — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance["write failure"]
- Propagate failure to locate the common directory for nonempty pairs — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance["common directory failure"]

## read_marked_files

- Do not read a directory and report no lines — src/file_markers_tests.rs::a_folder_is_not_read_and_has_no_markers
- Treat a missing file as unmarked — src/file_markers_tests.rs::a_missing_file_has_no_markers
- Report a two-way conflict’s marker lines — src/file_markers_tests.rs::a_two_way_conflict_gives_its_marker_lines
- Return no lines for clean bytes — src/file_markers_tests.rs::clean_bytes_have_no_markers
- Propagate a read error other than not found — src/file_markers_tests.rs::another_read_error_is_returned
- Report FileRead for a symlink to a directory rather than skipping it as a directory — src/read_marked_files_tests.rs::a_link_to_a_directory_reports_a_file_read_error

## record_first_partners

- Order partners as the record's first in record order, then new ones in caller order — src/record_first_partners_tests.rs::orders_record_first_then_caller_order

## release_partners_settling

- Record a release operation with its key, actor, time, zone side and request move — src/release_op_tests.rs::every_field_is_set
- Replay own commits onto the first parent and remove partners — tests/partner_base/release.rs::release_with_own_commits
- Move a request without own commits back to the zone side — tests/partner_base/release.rs::release_without_own_commits
- Report conflicted files without moving refs — tests/partner_base/release.rs::conflicted_release_moves_nothing
- Return NotOnPartners without moving refs — tests/partner_base/release.rs::release_without_partners_moves_nothing
- Take the zone receipt on release and list the settled path — tests/receipts/partners.rs::release_partners_settling_takes_zone_receipt
- Reject a parentless partner base as RootCommit — src/release_partners_settling_tests.rs::release_partners_errors["root base"]
- Name a missing request ref on a partner base — src/release_partners_settling_tests.rs::release_partners_errors["missing request"]
- Propagate replay errors rather than returning a conflict — src/release_partners_settling_tests.rs::release_partners_errors["replay failure"]
- Propagate an operation-log refusal on release — src/release_partners_settling_tests.rs::release_partners_errors["log refusal"]

## replay_mapped_by_id_settling

- Map each source to its running tip and preserve an originally empty commit — tests/replay_mapped/main.rs::by_id_chain_keeps_source_empty_and_maps_each_running_tip
- Map dropped commits to onto — tests/replay_mapped/main.rs::by_id_dropped_and_empty_ranges_are_clean_onto
- Return no entries for an empty range — tests/replay_mapped/main.rs::by_id_dropped_and_empty_ranges_are_clean_onto
- Map only commits before the conflict and report the remaining range — tests/replay_mapped/main.rs::by_id_conflict_maps_only_preceding_commits
- Refuse a missing tip before merging — tests/replay_mapped/main.rs::by_id_refuses_non_commits_and_checks_onto_first
- Refuse a tree tip before merging — tests/replay_mapped/main.rs::by_id_refuses_non_commits_and_checks_onto_first
- Refuse a blob tip before merging — tests/replay_mapped/main.rs::by_id_refuses_non_commits_and_checks_onto_first
- Refuse a missing onto before inspecting the tip or merging — tests/replay_mapped/main.rs::by_id_refuses_non_commits_and_checks_onto_first
- Ignore remembered resolutions when replaying by ID — tests/replay_mapped/main.rs::remembered_resolution_applies_only_to_replay_not_mapped
- Settle the by-ID conflict from onto and map the source to the clean tip — tests/receipts/mapped.rs::replay_mapped_by_id_settling_conflict
- Report a repeatedly settled receipt once across by-ID steps — tests/receipts/mapped.rs::replay_mapped_by_id_settling_deduplicates
- Keep both non-receipt changes in the by-ID replay — tests/receipts/mapped.rs::replay_mapped_by_id_settling_deduplicates
- Never request native replay or check its availability — tests/replay_mapped/main.rs::replay_mapped_never_asks_git_to_replay_and_merges_only_a_non_empty_range
- Merge only a nonempty range — tests/replay_mapped/main.rs::replay_mapped_never_asks_git_to_replay_and_merges_only_a_non_empty_range

## replay_mapped_continued_settling

- Map the conflicted commit to its resolution — src/replay_mapped_continued_in_tests.rs::maps_the_conflicted_commit_to_where_the_replay_goes_on_then_the_remaining["resolved kept"]
- Map an emptied resolution back to the running tip — src/replay_mapped_continued_in_tests.rs::maps_the_conflicted_commit_to_where_the_replay_goes_on_then_the_remaining["resolved emptied"]
- Chain the remaining mappings from the resolution — src/replay_mapped_continued_in_tests.rs::maps_the_conflicted_commit_to_where_the_replay_goes_on_then_the_remaining["remaining replayed onto resolved"]
- Check onto before reading the conflicted commit — src/replay_mapped_continued_in_tests.rs::refuses_a_missing_onto_first_and_a_root_commit["onto missing"]
- Reject a parentless conflicted commit — src/replay_mapped_continued_in_tests.rs::refuses_a_missing_onto_first_and_a_root_commit["root commit"]
- Map the resolution and each clean successor — tests/replay_mapped/continued.rs::continues_clean_and_maps_each_commit
- Continue from the prior tip when resolution empties the commit — tests/replay_mapped/continued.rs::drops_emptied_resolution_before_continuing
- Finish at the retained resolution with no remaining work — tests/replay_mapped/continued.rs::empty_remaining_keeps_resolution
- End at the prior tip when the last resolution empties the commit — tests/replay_mapped/continued.rs::empty_remaining_drops_emptied_resolution
- Return the mapped prefix and remaining commits at a second conflict — tests/replay_mapped/continued.rs::second_conflict_reports_unreplayed_commits_and_mapping
- Ignore a remembered resolution at the second conflict — tests/replay_mapped/continued.rs::second_conflict_ignores_remembered_resolution
- Settle a later receipt from the running tip — tests/replay_mapped/continued.rs::remaining_receipt_settles_to_running_tip
- Continue a real paused mapping from the supplied resolved commit — tests/replay_mapped/continued.rs::resolved_commit_finishes_continued_mapped_replay_cleanly
- Re-make and map a bridge after a conflict resolution, keeping its partner parent and the resolved tree as the continued tip — tests/replay_mapped/continued.rs::continues_across_bridge_after_resolution
- Refuse missing onto before missing inputs and keep refs intact — tests/replay_mapped/continued.rs::missing_onto_is_refused_before_missing_inputs
- Reject a conflicted commit with multiple parents as MergeCommit — src/replay_mapped_continued_settling_tests.rs::conflicted_merge_commit_is_rejected

## replay_mapped_settling

- Refuse a missing onto before a missing tip — src/replay_mapped_in_tests.rs::missing_onto_is_refused_before_missing_tip
- Name a missing tip ref before listing commits — src/replay_mapped_in_tests.rs::missing_tip_is_refused_with_its_ref_name_before_the_rev_list
- Return onto and no mappings for an empty range without native replay — src/replay_mapped_in_tests.rs::an_empty_range_is_clean_at_onto_with_no_entries_and_never_asks_for_git_replay
- An empty step list returns the starting tip without calling a step — src/map_steps_tests.rs::an_empty_list_is_clean_at_start_with_no_entries_and_no_step
- Map clean steps in source order and chain running tips — src/map_steps_tests.rs::clean_steps_map_each_commit_to_its_new_commit_in_order_and_chain_the_running_tip
- Map a dropped middle commit to the previous result — src/map_steps_tests.rs::a_dropped_middle_commit_maps_to_the_previous_new_commit
- Map a dropped first commit to the starting tip — src/map_steps_tests.rs::a_dropped_first_commit_maps_to_start
- Map every source to the start if all drop — src/map_steps_tests.rs::every_commit_dropped_is_clean_at_start_with_every_entry_start
- Keep the previous tip when the last commit drops — src/map_steps_tests.rs::a_dropped_last_commit_leaves_the_previous_new_commit_as_the_tip
- Stop when the second commit conflicts and return only the first mapping — src/map_steps_tests.rs::a_conflict_at_the_second_maps_only_the_first_and_stops
- Return a step error immediately — src/map_steps_tests.rs::an_error_from_a_step_returns_at_once
- Do not request resolution keys with remembering disabled — src/replay_commit_tests.rs::conflicted_with_remembering_off_asks_no_key
- Map both clean commits ending at the returned tip — tests/replay_mapped/main.rs::clean_range_of_two_maps_each_commit_to_its_replayed_commit_and_the_last_to_the_tip
- Map a re-made bridge merge with its partner still a parent — tests/replay_mapped/main.rs::bridge_mapping_keeps_the_partner_as_a_parent
- Map only the first-parent line when a bridge partner is inside the range — tests/replay_mapped/main.rs::bridge_partner_inside_range_is_not_mapped_or_replayed
- Map only the first-parent line across two bridge merges, retaining each partner parent and skipping an off-line pause, ending at a tree equal to the merge of tip and onto — tests/replay_mapped/main.rs::bridge_merges_in_ting_shape_replay_on_the_first_parent_line_and_skip_the_off_line_pause
- Map the first emptied commit to onto and parent its successor there — tests/replay_mapped/main.rs::emptied_first_commit_maps_to_onto_and_the_next_commit_sits_on_onto
- Map an emptied middle commit to its predecessor — tests/replay_mapped/main.rs::emptied_middle_commit_maps_to_the_previous_replayed_commit
- Map the last emptied commit to the preceding tip — tests/replay_mapped/main.rs::emptied_last_commit_maps_to_the_previous_replayed_commit_which_is_the_tip
- Return onto for every dropped source — tests/replay_mapped/main.rs::every_commit_dropped_is_clean_onto_and_every_entry_maps_to_onto
- Keep a source-empty commit with its parent’s tree — tests/replay_mapped/main.rs::already_empty_source_commit_is_kept_as_a_new_commit_with_its_parents_tree
- Return clean onto and no mappings for an empty range — tests/replay_mapped/main.rs::empty_range_is_clean_onto_with_no_entries
- Match ordinary replay’s second-commit conflict and map only the first — tests/replay_mapped/main.rs::conflict_at_the_second_of_three_maps_only_the_first_and_matches_replays_conflict
- With normal Git selection, preserve the ordinary replay chain of trees, messages and authors — tests/replay_mapped/main.rs::replay_and_replay_mapped_give_the_same_chain_of_trees_messages_and_authors["native"]
- With fallback forced, preserve the ordinary replay chain of trees, messages and authors — tests/replay_mapped/main.rs::replay_and_replay_mapped_give_the_same_chain_of_trees_messages_and_authors["fall-back"]
- Leave a remembered conflict unresolved in mapped replay — tests/replay_mapped/main.rs::remembered_resolution_applies_only_to_replay_not_mapped
- Settle the conflict from onto and map the source to the clean tip — tests/receipts/mapped.rs::replay_mapped_settling_conflict
- Deduplicate receipts settled by successive commits — tests/receipts/mapped.rs::replay_mapped_settling_deduplicates
- Preserve both source mappings and their non-receipt changes — tests/receipts/mapped.rs::replay_mapped_settling_deduplicates
- Propagate a tip ref read failure as Git — src/replay_mapped_settling_tests.rs::tip_ref_read_failure_is_git
- Never request native replay or check its availability — tests/replay_mapped/main.rs::replay_mapped_never_asks_git_to_replay_and_merges_only_a_non_empty_range
- Merge only a nonempty range — tests/replay_mapped/main.rs::replay_mapped_never_asks_git_to_replay_and_merges_only_a_non_empty_range

## replay_range_start_with_origin

- Advance to a later recorded base on the request — src/replay_start_tests.rs::replay_start_takes_the_later_of_base_and_fork["base later"]
- Keep the more recent zone fork — src/replay_start_tests.rs::replay_start_takes_the_later_of_base_and_fork["merge base later"]
- Ignore a base outside the request — src/replay_start_tests.rs::replay_start_takes_the_later_of_base_and_fork["base not in the request"]
- Start at the zone fork without a base — src/replay_start_tests.rs::replay_start_takes_the_later_of_base_and_fork["no base"]
- Advance past a later origin fork — src/replay_start_past_origin_tests.rs::replay_start_past_origin_advances_only_to_a_later_fork["origin fork later"]
- Never retreat to an earlier or unrelated origin fork — src/replay_start_past_origin_tests.rs::replay_start_past_origin_advances_only_to_a_later_fork["origin fork earlier or off line"]
- Exclude develop commits with an origin tip — tests/replay_origin/main.rs::replay_range_start_with_origin_excludes_develop[Some(&develop)]
- Keep the original fork without an origin — tests/replay_origin/main.rs::replay_range_start_with_origin_excludes_develop[None]
- Return None when zone and request lack a common ancestor — src/replay_range_start_with_origin_tests.rs::replay_range_start_with_origin_returns_none_for_an_unrelated_zone
- Keep the selected start when the origin has no common ancestor with the request — src/replay_range_start_with_origin_tests.rs::replay_range_start_with_origin_keeps_the_start_for_an_unrelated_origin
- Propagate a failed ancestry query — src/replay_range_start_with_origin_tests.rs::replay_range_start_with_origin_propagates_an_ancestry_failure

## replay_settling

- Propagate an onto lookup failure as Git — src/replay_in_tests.rs::failed_onto_lookup_passes_through_as_git
- Refuse a missing onto before a missing tip — src/replay_in_tests.rs::missing_onto_is_refused_before_missing_tip
- Reject a missing tip before replay or merge — src/replay_in_tests.rs::missing_tip_is_refused_before_any_replay_or_merge
- Accept a native result without empty commits — src/replay_in_tests.rs::clean_replay_no_empty_commits
- Fall back if native replay adds empty commits — src/replay_in_tests.rs::clean_replay_extra_empty_falls_back
- Accept a native result preserving an existing empty commit — src/replay_in_tests.rs::clean_replay_keeps_already_empty
- Use fallback rather than native replay for a range containing a bridge merge — src/replay_in_tests.rs::bridge_range_uses_fallback_instead_of_native_replay
- Refuse a non-bridge merge range without writing a commit — src/replay_in_tests.rs::non_bridge_merge_range_is_refused_without_a_commit
- Use fallback conflict details when native replay conflicts — src/replay_in_tests.rs::available_and_conflicted_returns_the_fallbacks_conflict
- Use the new ID from the tip update — src/read_git_replay_tests.rs::the_tip_update_gives_its_new_value
- Find the tip after an unrelated update — src/read_git_replay_tests.rs::the_tip_update_is_found_when_it_is_second
- No updates request fallback — src/read_git_replay_tests.rs::no_updates_gives_none_so_the_fallback_runs
- Updates omitting the requested tip give TipNotReplayed — src/read_git_replay_tests.rs::updates_without_the_tip_are_refused_naming_the_tip
- A native conflict requests fallback — src/read_git_replay_tests.rs::conflicted_gives_none
- Count no empty commits in an empty range — src/count_empty_tests.rs::count_empty_no_commits
- Count zero empty commits when every tree changes — src/count_empty_tests.rs::count_empty_nonempty_commits
- Count one empty commit among changing ones — src/count_empty_tests.rs::count_empty_one_among_others
- Do not count a root as empty — src/count_empty_tests.rs::count_empty_root_is_not_empty
- Count a merge matching its first parent — src/count_empty_tests.rs::count_empty_merge_equal_to_first
- Do not count a merge matching only its second parent — src/count_empty_tests.rs::count_empty_merge_equal_only_to_second
- Replaying no commits returns the start — src/replay_commits_tests.rs::an_empty_list_is_clean_at_start
- An empty fallback range ends at onto — src/replay_fallback_tests.rs::empty_range_is_clean_at_onto
- Chain clean fallback commits onto successive results — src/replay_fallback_tests.rs::three_clean_commits_chain_each_onto_the_last_new_commit
- Chain fallback commits through a re-made bridge merge — src/replay_fallback_tests.rs::clean_commits_chain_through_a_bridge_merge
- Replay only the first-parent line when a bridge partner is inside the range — src/replay_fallback_tests.rs::bridge_partner_inside_range_is_not_replayed
- At a second-commit conflict do not visit the third commit — src/replay_fallback_tests.rs::conflict_on_the_second_stops_with_the_state_and_never_touches_the_third
- Merge from the source parent and keep message and author — src/replay_commit_tests.rs::clean_merges_from_the_parent_and_commits_keeping_message_and_author
- Do not write a commit emptied by replay — src/replay_commit_tests.rs::a_commit_whose_merge_equals_the_running_tree_is_dropped_and_writes_no_commit
- Rewrite an already empty source as a commit — src/replay_commit_tests.rs::a_commit_already_empty_at_its_source_is_kept_as_a_new_commit
- Compare emptiness to the running tip rather than onto — src/replay_commit_tests.rs::emptiness_is_judged_against_the_running_tips_tree_not_ontos
- Return conflict tree and paths without writing when no key matches — src/replay_commit_tests.rs::conflicted_with_no_remembered_key_gives_tree_and_files_and_writes_no_commit
- Reject a root before merging or writing — src/replay_commit_tests.rs::root_commit_is_refused_before_any_merge
- Re-make a bridge merge with its ancestry and metadata, without merging or settling — src/replay_commit_tests.rs::bridge_merge_keeps_ancestry_and_metadata_without_merging_or_settling
- Re-make a bridge on the running tip's tree with its other parents in order and its message and author, without merging — src/remake_bridge_tests.rs::remake_bridge_keeps_running_tree_ordered_partners_and_source_metadata_without_merging
- Take the single parent or a bridge's first parent; refuse a root or a non-bridge merge — src/replay_parent_tests.rs::replay_parent_accepts_single_parents_and_only_first_tree_preserving_merges
- Reject a non-bridge merge before merging or writing — src/replay_commit_tests.rs::merge_commit_is_refused_before_any_merge
- Reject an empty author date before merge or commit — src/replay_commit_tests.rs::empty_author_date_is_refused_before_any_merge_and_writes_no_commit
- Use the running receipt even with remembering off — src/replay_commit_tests.rs::receipt_paths_settle_to_the_running_tip_before_remembered_resolutions[Remembering::Off]
- Settle receipts before looking up the remaining conflicts — src/replay_commit_tests.rs::receipt_paths_settle_to_the_running_tip_before_remembered_resolutions[Remembering::On]
- Drop a changed source whose result matches the running tree — crates/wuji-types/src/dropped_as_emptied_tests.rs::dropped_as_emptied["emptied by the replay"]
- Keep a matching result when the source matched its parent — crates/wuji-types/src/dropped_as_emptied_tests.rs::dropped_as_emptied["already empty at its source"]
- Avoid the parent lookup when the result differs from the running tree — crates/wuji-types/src/dropped_as_emptied_tests.rs::dropped_as_emptied["differs from the running tip, source changed its parent"]
- Read all three blobs for a complete key — src/resolution/resolution_key_at_tests.rs::keys_the_three_blobs_or_stops_at_the_first_side_without_one["full key"]
- Stop at a missing base blob — src/resolution/resolution_key_at_tests.rs::keys_the_three_blobs_or_stops_at_the_first_side_without_one["base missing"]
- Stop at a non-blob on our side — src/resolution/resolution_key_at_tests.rs::keys_the_three_blobs_or_stops_at_the_first_side_without_one["ours a folder"]
- Propagate a Git failure on their side — src/resolution/resolution_key_at_tests.rs::keys_the_three_blobs_or_stops_at_the_first_side_without_one["theirs fails"]
- Use full SHA-1 IDs for a resolution key — src/resolution/resolution_name_tests.rs::names_each_key_or_none["full sha1 key"]
- Keep base, ours and theirs in that order — src/resolution/resolution_name_tests.rs::names_each_key_or_none["sides keep their order"]
- Keep all SHA-256 digits — src/resolution/resolution_name_tests.rs::names_each_key_or_none["sha256 ids at full length"]
- No base means no key — src/resolution/resolution_name_tests.rs::names_each_key_or_none["no base"]
- No ours means no key — src/resolution/resolution_name_tests.rs::names_each_key_or_none["no ours"]
- No theirs means no key — src/resolution/resolution_name_tests.rs::names_each_key_or_none["no theirs"]
- Look under wuji/resolutions in the absolute common directory — src/resolution/resolution_path_tests.rs::puts_the_entry_under_wuji_resolutions["/repo/.git"]
- Preserve a relative common directory for resolution lookups — src/resolution/resolution_path_tests.rs::puts_the_entry_under_wuji_resolutions["relative/.git"]
- Read a newline-terminated SHA-1 ID — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["sha1 entry"]
- Read a newline-terminated SHA-256 ID — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["sha256 entry"]
- Ignore an unterminated ID — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["no newline"]
- Ignore an extra newline — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["two newlines"]
- Ignore text following the newline — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["text after the newline"]
- Ignore a two-ID entry — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["two lines"]
- Ignore a space after the ID — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["trailing space"]
- Ignore non-hex text — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["not hex"]
- Ignore a newline without an ID — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["just a newline"]
- Ignore an empty entry — src/resolution/decode_resolution_tests.rs::reads_one_id_and_one_newline_or_nothing["empty"]
- Read back an encoded all-zero SHA-1 ID — src/resolution/decode_resolution_tests.rs::reads_back_what_encode_resolution_writes
- Read back an encoded all-f SHA-1 ID — src/resolution/decode_resolution_tests.rs::reads_back_what_encode_resolution_writes
- Read back an encoded SHA-256 ID — src/resolution/decode_resolution_tests.rs::reads_back_what_encode_resolution_writes
- Keep authors, messages and trailers without moving refs — tests/replay.rs::clean_replay_keeps_each_author_message_and_trailer_and_moves_no_ref
- Report original commit, replayed tip, remainder, tree and paths on conflict — tests/replay.rs::conflict_names_the_original_commit_replayed_tip_remaining_commits_tree_and_files
- Refuse a missing onto before replay or commit — tests/replay.rs::missing_onto_is_typed_refusal_before_any_replay_or_commit
- With normal Git selection, drop newly empty commits but keep source-empty commits — tests/replay.rs::emptied_commit_drops_and_already_empty_source_commit_is_kept["native"]
- With fallback forced, drop newly empty commits but keep source-empty commits — tests/replay.rs::emptied_commit_drops_and_already_empty_source_commit_is_kept["fall-back"]
- With normal Git selection, return onto when the only commit drops — tests/replay.rs::range_of_only_an_emptied_commit_replays_to_onto["native"]
- With fallback forced, return onto when the only commit drops — tests/replay.rs::range_of_only_an_emptied_commit_replays_to_onto["fall-back"]
- With normal Git selection, keep the previous replayed tip when the last commit drops — tests/replay.rs::emptied_last_commit_leaves_the_replayed_previous_commit_as_tip["native"]
- With fallback forced, keep the previous replayed tip when the last commit drops — tests/replay.rs::emptied_last_commit_leaves_the_replayed_previous_commit_as_tip["fall-back"]
- Name the original commit when fallback refuses an empty author date — tests/replay.rs::fallback_refuses_empty_author_date_naming_the_original_commit
- Apply the remembered resolution during ordinary replay — tests/replay_mapped/main.rs::remembered_resolution_applies_only_to_replay_not_mapped
- A first conflict leaves the tip at onto and all later commits pending — tests/resolution/outcomes.rs::first_replay_conflict_stops_at_onto_with_every_later_commit_remaining_and_no_commit_write
- Preserve a remembered fill through a second conflict resolved in another request — tests/resolution/remembered.rs::remembered_fill_survives_a_second_conflict_resolved_in_another_request
- Reuse a resolution for the same three blobs — tests/resolution/remembered.rs::same_blobs_are_remembered
- A changed incoming blob keeps the conflict — tests/resolution/remembered.rs::different_theirs_stays_conflicted
- Do not remember an add/add conflict — tests/resolution/remembered.rs::added_on_both_sides_is_not_remembered
- Do not reuse a deleted resolution — tests/resolution/remembered.rs::deleted_resolution_is_not_remembered
- Treat a missing stored blob as unknown — tests/resolution/remembered.rs::missing_stored_blob_is_unknown
- Treat malformed store data as unknown — tests/resolution/remembered.rs::malformed_store_is_unknown
- Propagate native replay command failures — src/replay_settling_tests.rs::native_replay_failure_is_propagated
- Ignore a remembered fill for a non-UTF-8 path — src/fill_remembered_tests.rs::a_path_that_is_not_unicode_is_kept_and_never_filled
- Fill a remembered resolution for a plain file — src/fill_remembered_tests.rs::fill_remembered_kind_rows["plain file"]
- Fill a remembered resolution for an executable file — src/fill_remembered_tests.rs::fill_remembered_kind_rows["executable file"]
- Keep a remembered link conflicted and never fill it — src/fill_remembered_tests.rs::fill_remembered_kind_rows["link"]
- Keep a remembered nested repository conflicted and never fill it — src/fill_remembered_tests.rs::fill_remembered_kind_rows["nested repository"]
- Stop at a gitlink on the base side: no key, store not read, path kept — src/fill_remembered_gitlink_tests.rs::fill_remembered_gitlink_side_rows["gitlink on base"]
- Stop at a gitlink on the ours side: no key, store not read, path kept — src/fill_remembered_gitlink_tests.rs::fill_remembered_gitlink_side_rows["gitlink on ours"]
- Stop at a gitlink on the theirs side: no key, store not read, path kept — src/fill_remembered_gitlink_tests.rs::fill_remembered_gitlink_side_rows["gitlink on theirs"]
- Propagate failure to build a tree containing remembered blobs — src/replay_settling_tests.rs::remembered_blob_tree_failure_is_propagated
- Propagate a failed lookup when building the resolution key — src/resolution/resolution_key_at_tests.rs::keys_the_three_blobs_or_stops_at_the_first_side_without_one["lookup fails"]

## range_has_merge

- Find no merge in a linear range — src/range_has_merge_tests.rs::only_a_merge_inside_the_range_counts["linear range"]
- Find a merge inside the range — src/range_has_merge_tests.rs::only_a_merge_inside_the_range_counts["merge in range"]
- Ignore a merge reachable only from the base — src/range_has_merge_tests.rs::only_a_merge_inside_the_range_counts["merge reachable only from base"]
- Find no merge in an empty range — src/range_has_merge_tests.rs::only_a_merge_inside_the_range_counts["empty range"]

## resolve_on_base_settling

- Return NothingToResolve without state — src/decide_resolve_tests.rs::no_state_is_nothing_to_resolve
- Finish cleanup when the request already reached the saved tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_already_there_finishes
- Report StateStale for a different request tip — src/decide_resolve_tests.rs::ref_moved_elsewhere_is_stale
- Report StateStale without an actual tip for a missing ref — src/decide_resolve_tests.rs::ref_gone_is_stale_with_no_actual
- Resume the saved move without reading markers when still at the original tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_still_at_the_request_tip_rebases_without_reading_markers
- Write the saved files before checking markers — src/decide_resolve_tests.rs::files_not_written_writes_the_state_tree_and_files_without_reading_markers
- Report only marked files in their original order — src/decide_resolve_tests.rs::marked_files_are_still_marked_and_only_those_in_order
- Continue with the caller tree after markers clear — src/decide_resolve_tests.rs::no_marks_left_continues_with_the_callers_tree
- Propagate a marker read failure — src/decide_resolve_tests.rs::a_marker_read_that_fails_is_returned_as_the_error
- Refuse a moved request before checking markers — src/decide_resolve_tests.rs::ref_moved_is_stale_without_reading_markers
- Refuse a saved move if the ref matches neither tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_elsewhere_is_stale
- Carry the saved folder tree through cleanup — src/decide_resolve_tests.rs::finish_carries_the_states_saved_folder_tree
- Carry the saved folder tree through a resumed move — src/decide_resolve_tests.rs::rebase_carries_the_states_saved_folder_tree
- Start accumulated paths in round order — src/accumulate_paths_tests.rs::no_earlier_paths_gives_the_round_in_order
- Append new paths after earlier rounds — src/accumulate_paths_tests.rs::disjoint_rounds_keep_earlier_first_then_the_round
- Do not re-add a path from an earlier round — src/accumulate_paths_tests.rs::a_path_seen_in_an_earlier_round_is_not_added_again
- Include a repeated path once per accumulated list — src/accumulate_paths_tests.rs::a_repeat_within_the_round_is_listed_once
- Keep accumulated paths across an empty round — src/accumulate_paths_tests.rs::an_empty_round_leaves_the_earlier_paths
- Keep earlier conflict paths and append new paths once on another pause — src/after_replay_tests.rs::a_later_round_pause_keeps_the_earlier_paths_then_adds_its_new_ones_once
- Carry both bases across a pause — src/after_replay_tests.rs::a_pause_given_a_base_and_a_base_before_keeps_both_and_a_clean_replay_still_rebases
- A clean replay with bases still rebases — src/after_replay_tests.rs::a_pause_given_a_base_and_a_base_before_keeps_both_and_a_clean_replay_still_rebases
- Overlay all rounds’ resolved paths on the original request tree — src/resolved_folder_tree_tests.rs::builds_the_old_tips_tree_with_every_rounds_paths_from_the_callers_tree
- Name a path from an earlier round that became a folder — src/resolved_folder_tree_tests.rs::an_earlier_rounds_path_that_became_a_folder_is_refused_naming_it
- Keep the saved merge base and partners — src/state_base_after_tests.rs::the_kept_base_else_onto_with_no_partners[Some(merge)]
- Use onto without partners when no base was kept — src/state_base_after_tests.rs::the_kept_base_else_onto_with_no_partners[None]
- Put the resolved work on the partner merge rebuilt over onto and answer that base — tests/partner_base/resolve_keeps_partners.rs::unchanged_resolve_puts_the_resolved_work_on_the_rebuilt_merge
- Join the zone without the conflict after a resolve that kept the partners — tests/partner_base/resolve_keeps_partners.rs::next_join_with_unchanged_inputs_after_the_resolve_is_zone_joined
- Remerge onto a partner side moved after the resolve — tests/partner_base/resolve_keeps_partners.rs::partner_moved_after_the_resolve_remerges_onto_its_new_side
- Answer the paused base without a partner the moved zone holds — tests/partner_base/resolve_keeps_partners.rs::partner_the_moved_zone_holds_is_dropped_and_resolve_answers_the_paused_base
- Stand on onto and carry the conflicting partner and files when the rebuilt merge conflicts — tests/partner_base/resolve_keeps_partners.rs::rebuilt_merge_conflicting_leaves_the_partners_then_the_named_join_is_partners_conflicted
- End on onto with no partners when the remerge dropped every partner — tests/partner_base/resolve_keeps_partners.rs::remerge_that_dropped_every_partner_resolves_onto_the_zone_with_none
- Make no merge and keep the tip for a plain or a moved-case pause — src/resolve_partner_merge_tests.rs::resolve_partner_merge_makes_no_merge_outside_the_unchanged_case
- Remerge onto a zone tip moved after the resolve — tests/partner_base/resolve_keeps_partners.rs::zone_moved_after_the_resolve_remerges_onto_the_new_zone_tip
- Finish a resolve killed before or after its final op with the rebuilt merge, recorded once — tests/partner_base/resolve_keeps_partners.rs::resolve_resumed_after_a_kill_answers_the_rebuilt_merge
- Finish a resumed resolve whose saved tip is on onto without the merge on the rebuilt merge with the partners — src/resume_rebase_tests.rs::resolve_resuming_a_pre_merge_rebased_to_finishes_on_the_rebuilt_merge
- Save the rebuilt tip before the op so a resume killed after it finishes there — src/resume_rebase_tests.rs::resolve_resuming_a_pre_merge_rebased_to_finishes_on_the_rebuilt_merge
- Finish on the rebuilt merge with its partners and remove the state file when the saved tip stands on that merge — src/resume_finish_tests.rs::resume_finish_answers_the_saved_tip_and_the_base_it_stands_on["tip on the merge"]
- Finish on the saved base with no partners, moving no ref, when the saved tip is not on the rebuilt merge — src/resume_finish_tests.rs::resume_finish_answers_the_saved_tip_and_the_base_it_stands_on["tip off the merge"]
- Answer a failed state file removal as its error — src/resume_finish_tests.rs::resume_finish_answers_a_failed_state_removal_as_its_error
- Record absence for a new resolution — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["new key with none"]
- Remember the old blob on the first change — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["new key with a blob"]
- Update only the after blob for a repeated key — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["listed key written again"]
- Preserve original absence across repeated changes — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["listed key with no entry written again"]
- Append new keys in encounter order — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["order kept"]
- Keep a repeated key at its first position — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after["a listed key keeps its place"]
- Write ordered zone partners after folder_tree — src/state_codec/encode_join_state_tests.rs::a_base_and_its_partners_follow_folder_tree_in_order[partners]
- Escape a request name between zone and tip — src/state_codec/encode_join_state_tests.rs::a_base_and_its_partners_follow_folder_tree_in_order[request]
- Write an empty partners array for a plain base — src/state_codec/encode_join_state_tests.rs::a_base_and_its_partners_follow_folder_tree_in_order[Vec::new()]
- Write the prior base after folder_tree without a current base — src/state_codec/encode_join_state_tests.rs::a_base_before_follows_the_base_keys_or_folder_tree[None]
- Write the prior base after current base keys — src/state_codec/encode_join_state_tests.rs::a_base_before_follows_the_base_keys_or_folder_tree[Some(after)]
- Write resolution strings last with key, before and after — src/state_codec/encode_join_state_tests.rs::resolutions_are_written_last_as_key_before_after_strings[None]
- Place resolutions after the prior base when present — src/state_codec/encode_join_state_tests.rs::resolutions_are_written_last_as_key_before_after_strings[Some(before)]
- Write a SHA-1 resolution with exactly one newline — src/resolution/encode_resolution_tests.rs::writes_the_hex_and_one_newline["abcdef0123456789abcdef0123456789abcdef01"]
- Write a SHA-256 resolution with exactly one newline — src/resolution/encode_resolution_tests.rs::writes_the_hex_and_one_newline["00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff"]
- Record a resolution-prefixed key with the two IDs — src/resolution/encode_resolution_value_tests.rs::a_pair_is_its_key_after_the_prefix_and_its_two_blobs[ResolutionPair { key: "0123abcd".to_string(), before: Some(oid("1111111111111111111111111111111111111111")), after: oid("2222222222222222222222222222222222222222"), }]
- Use none for a missing prior value — src/resolution/encode_resolution_value_tests.rs::a_pair_is_its_key_after_the_prefix_and_its_two_blobs[ResolutionPair { key: "k".to_string(), before: None, after: oid("3333333333333333333333333333333333333333"), }]
- Preserve long IDs in operation values — src/resolution/encode_resolution_value_tests.rs::a_pair_is_its_key_after_the_prefix_and_its_two_blobs[ResolutionPair { key: "long".to_string(), before: Some(oid(&sha256)), after: oid(&sha256) }]
- Record the saved tree as one folder_tree value — src/folder_tree_values_tests.rs::a_folder_tree_is_one_pair_named_folder_tree
- Reject a saved rebased_to without folder_tree and name both fields — src/folder_tree_values_tests.rs::no_folder_tree_is_refused_naming_rebased_to_and_folder_tree
- Record base_before then base_after as encoded request bases — src/base_values_tests.rs::base_values_is_base_before_then_base_after
- Record the pause without a trailing newline and clear the final tip and folder tree — src/join_state_value_tests.rs::a_rebased_state_is_recorded_with_rebased_to_and_folder_tree_null_and_no_newline
- Preserve the recorded text when both final fields were already clear — src/join_state_value_tests.rs::a_state_already_without_them_gives_the_same_text
- Recover the pre-move pause from a finished state — src/join_state_value_tests.rs::the_value_decodes_to_the_state_with_both_cleared
- Keep an empty remainder and false written flag — src/join_state_value_tests.rs::the_value_decodes_to_the_state_with_both_cleared
- Clear a final tip even without a folder tree — src/join_state_value_tests.rs::the_value_decodes_to_the_state_with_both_cleared
- Keep escaped current and accumulated paths intact — src/join_state_value_tests.rs::the_value_decodes_to_the_state_with_both_cleared
- Reject a non-UTF-8 path when recording the pause — src/join_state_value_tests.rs::a_conflicted_path_that_is_not_utf8_is_the_error
- Exclude resolution pairs from the recorded pause itself — src/join_state_value_tests.rs::a_state_holding_resolutions_is_recorded_without_them
- Finish a partner replay conflict with its new base — tests/partner_base/main.rs::moved_partner_replay_conflict_resolves_with_new_base
- Stand on onto and list each partner of the merge with the replay's files when the resolved work conflicts on the rebuilt merge — tests/partner_base/main.rs::unchanged_base_resolve_conflicting_on_the_rebuilt_merge_leaves_the_partners
- Record both bases after a partner resolve — tests/partner_base/recorded_base.rs::partner_resolve_records_bases
- Record both bases after a plain resolve — tests/partner_base/recorded_base.rs::plain_resolve_records_bases
- Record the folder tree on the completed operation — tests/real_join.rs::a_completed_resolve_records_folder_tree_on_its_final_op
- Use the current run’s matcher on continuation — tests/receipts/resolve.rs::resolve_on_base_settling_uses_current_matcher
- Leave a later receipt conflicted without a matcher — tests/receipts/resolve.rs::resolve_on_base_settling_without_matcher_conflicts
- Retry after saving the tip without replaying or moving twice — tests/resolution/interrupted.rs::a_refused_final_op_after_rebased_to_is_saved_repeats_without_replaying_or_moving_twice
- Finish cleanup on repeat after the ref moved without moving it again — tests/resolution/interrupted.rs::a_failed_state_removal_after_the_ref_moved_finishes_on_repeat_without_another_move
- Return every round’s resolved paths over the original tip — tests/resolution/folder_trees.rs::two_round_resolution_returns_every_rounds_paths_over_old_tip
- Keep the pause when an earlier path becomes a directory — tests/resolution/folder_trees.rs::earlier_round_path_becoming_a_folder_refuses_the_final_handoff_and_keeps_the_pause
- Return the same durable folder tree after final state removal fails — tests/resolution/folder_trees.rs::a_failed_state_removal_after_the_final_two_round_op_repeats_the_same_folder_tree_from_durable_state
- Refuse missing state without changing history — tests/resolution/outcomes.rs::missing_corrupt_and_unreadable_state_refuse_without_moving_history["missing"]
- Refuse malformed state without changing history — tests/resolution/outcomes.rs::missing_corrupt_and_unreadable_state_refuse_without_moving_history["corrupt"]
- Refuse unreadable state without changing history — tests/resolution/outcomes.rs::missing_corrupt_and_unreadable_state_refuse_without_moving_history["directory"]
- Write conflict files on the first run without moving refs — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Chain remaining commits from the resolution rather than onto — tests/resolution/outcomes.rs::two_remaining_commits_chain_from_the_resolved_start_not_the_original_onto
- Save a new pause at a later conflict — tests/resolution/outcomes.rs::a_later_conflict_saves_new_pause_and_continuing_it_preserves_the_resolved_start
- Refuse a repeat while conflict markers remain — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Rewrite partial edits if interrupted before saving the written flag — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Commit only conflicted paths and log one final move — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Preserve the earlier resolution when continuing the later pause — tests/resolution/outcomes.rs::a_later_conflict_saves_new_pause_and_continuing_it_preserves_the_resolved_start
- Refuse a directory in the caller tree even when marker scanning skipped it — tests/resolution/outcomes.rs::real_directory_marker_skip_still_refuses_a_folder_in_the_callers_tree_before_committing
- Check onto before using an invalid caller tree — tests/resolution/outcomes.rs::missing_onto_is_named_before_overlay_or_commit_even_with_an_invalid_caller_tree
- Keep state and local work when the request moves — tests/resolution/outcomes.rs::changed_or_deleted_request_ref_is_stale_with_state_and_all_local_work_kept[false]
- Keep state and local work when the request disappears — tests/resolution/outcomes.rs::changed_or_deleted_request_ref_is_stale_with_state_and_all_local_work_kept[true]
- Record resolution values from two rounds in order — tests/resolution/put_back.rs::two_resolve_rounds_record_in_order_and_put_back_both
- Retain resolution values when retrying a refused final operation — tests/resolution/put_back.rs::repeat_after_refused_final_op_keeps_resolution_values
- Name wuji-join.json when the join state cannot be written — tests/resolution/unusual_paths.rs::resolve_reports_the_unwritable_join_state_path
- Resolve a path containing quotes, backslashes and escaped controls — tests/resolution/unusual_paths.rs::real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve
- Round-trip control characters in a resolved path — tests/resolution/unusual_paths.rs::real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve
- Round-trip a Unicode path — tests/resolution/unusual_paths.rs::real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve
- Keep comma and bracket characters inside the path — tests/resolution/unusual_paths.rs::real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve
- Delete the absent version in a delete/modify conflict without reverting unrelated zone work — tests/resolution/unusual_paths.rs::delete_modify_conflict_with_absent_version_is_skipped_then_deleted_without_reverting_unrelated_zone_work
- Replay only the line commits of a saved list that names a bridge's partner commits — tests/resolution/continue_line.rs::resolve_continues_a_legacy_bridge_pause
- Answer the saved partner commits as not_replayed — tests/resolution/continue_line.rs::resolve_continues_a_legacy_bridge_pause
- Remember no resolution for a partner commit — tests/resolution/continue_line.rs::resolve_continues_a_legacy_bridge_pause
- Refuse a pause on a partner commit as PausedOffLine before making the resolved commit — tests/resolution/continue_line.rs::resolve_refuses_a_legacy_partner_pause_without_effects
- Move no ref, log nothing and keep the state and the folder's files on that refusal — tests/resolution/continue_line.rs::resolve_refuses_a_legacy_partner_pause_without_effects
- Answer the saved partner commits as not_replayed when the continued replay pauses again, and save no partner commit in the new pause — tests/resolution/continue_line.rs::resolve_pauses_again_after_a_legacy_bridge_pause
- Report StateRemove on cleanup failure after moving the ref — src/resolve_on_base_settling_tests.rs::resolve_reports_ref_read_and_post_move_cleanup_failures["cleanup after move"]
- Report StateWrite when replacing a resolution entry fails — src/resolve_on_base_settling_tests.rs::resolve_reports_resolution_entry_write_failure
- Return Git on failure to read the request ref — src/resolve_on_base_settling_tests.rs::resolve_reports_ref_read_and_post_move_cleanup_failures["ref read"]

## continue_line

- Replay only the saved commits on the first-parent line and name a bridge's partner commits as not replayed, both in saved order — src/continue_line_tests.rs::continue_line_bridge_partners
- Replay every saved commit when all lie on the line — src/continue_line_tests.rs::continue_line_only_line_commits
- Accept a paused commit that is the tip and replay none of the saved commits — src/continue_line_tests.rs::continue_line_paused_at_tip
- Refuse a paused partner commit as PausedOffLine naming it and the tip — src/continue_line_tests.rs::continue_line_paused_on_partner
- Refuse a paused commit other than the tip when the first-parent range is empty — src/continue_line_tests.rs::continue_line_empty_first_parent_range
- Answer a git failure while reading the line as JoinError's Git failure — src/continue_line_tests.rs::continue_line_git_failure

## resolved_commit_of

- Commit the resolved tree on the replayed tip with the original author and message — src/resolved_commit_of_in_tests.rs::commits_the_resolved_tree_on_the_replayed_tip_with_message_and_author
- Reject an empty author date without writing a commit — src/resolved_commit_of_in_tests.rs::empty_author_date_is_refused_with_no_commit_written
- Use the resolved commit as the start of continued mapped replay — tests/replay_mapped/continued.rs::resolved_commit_finishes_continued_mapped_replay_cleanly
- Propagate a failed commit read as Git — src/resolved_commit_of_tests.rs::commit_read_and_write_failures_are_git_errors["commit_info"]
- Propagate a failed commit write as Git — src/resolved_commit_of_tests.rs::commit_read_and_write_failures_are_git_errors["commit_tree"]

## restore_join_state

- Read the pause recorded by a completed single-move resolve — src/recorded_join_state_tests.rs::a_resolves_final_op_gives_the_recorded_state
- Accept a valid recorded state when the move names the new tip — src/recorded_join_state_tests.rs::a_good_op_gives_the_recorded_state_whatever_its_moves_new_value
- Accept a valid recorded state when the move names the original tip — src/recorded_join_state_tests.rs::a_good_op_gives_the_recorded_state_whatever_its_moves_new_value
- Accept a valid recorded state when the move names another target — src/recorded_join_state_tests.rs::a_good_op_gives_the_recorded_state_whatever_its_moves_new_value
- Return NotAResolveOp for another operation kind — src/recorded_join_state_tests.rs::another_kind_is_not_a_resolve_op
- Reject an intent as unfinished — src/recorded_join_state_tests.rs::an_intent_or_failed_op_is_not_a_resolve_op
- Reject a failed resolve — src/recorded_join_state_tests.rs::an_intent_or_failed_op_is_not_a_resolve_op
- Reject an operation with two moves — src/recorded_join_state_tests.rs::two_moves_or_none_is_not_a_resolve_op
- Reject an operation without a move — src/recorded_join_state_tests.rs::two_moves_or_none_is_not_a_resolve_op
- Reject a record without values — src/recorded_join_state_tests.rs::no_values_is_not_a_resolve_op
- Reject a lone folder_tree value — src/recorded_join_state_tests.rs::a_plain_joins_op_with_only_folder_tree_is_not_a_resolve_op
- Use the first recorded join_state — src/recorded_join_state_tests.rs::the_first_of_two_join_state_values_is_taken
- Report the decoder’s reason for corrupt recorded state — src/recorded_join_state_tests.rs::a_value_that_does_not_decode_is_corrupt_with_the_decoders_reason
- Reject recorded state containing a final tip — src/recorded_join_state_tests.rs::a_recorded_rebased_to_or_folder_tree_is_corrupt
- Reject recorded state containing a folder tree — src/recorded_join_state_tests.rs::a_recorded_rebased_to_or_folder_tree_is_corrupt
- Reject resolution pairs embedded in the recorded pause — src/recorded_join_state_tests.rs::a_recorded_state_with_resolutions_is_corrupt
- Require the recorded request ref to match the move — src/recorded_join_state_tests.rs::a_recorded_request_ref_other_than_the_moved_ref_is_corrupt
- Reject an old tip different from the paused request tip — src/recorded_join_state_tests.rs::a_move_not_from_the_recorded_request_tip_is_corrupt
- Reject a move that created the request ref — src/recorded_join_state_tests.rs::a_move_not_from_the_recorded_request_tip_is_corrupt
- Return RestoreStale when the ref has moved elsewhere — src/decide_restore_tests.rs::a_request_ref_elsewhere_is_stale
- Return RestoreStale without an actual tip when the ref is gone — src/decide_restore_tests.rs::a_request_ref_gone_is_stale_with_no_actual
- A moved or absent request takes priority over the exact pause — src/decide_restore_tests.rs::stale_wins_over_every_existing_file
- A moved or absent request takes priority over its own finished state — src/decide_restore_tests.rs::stale_wins_over_every_existing_file
- A moved or absent request takes priority over another pause — src/decide_restore_tests.rs::stale_wins_over_every_existing_file
- Write the recorded pause when no file exists — src/decide_restore_tests.rs::no_file_is_write
- Return AlreadyRestored for an exact match — src/decide_restore_tests.rs::a_file_holding_the_recorded_state_is_already_restored
- Overwrite the undone resolve’s own finished state — src/decide_restore_tests.rs::the_undone_resolves_own_finished_state_is_overwritten
- Allow replacement with only rebased_to set — src/decide_restore_tests.rs::only_rebased_to_or_only_folder_tree_set_is_still_the_same_join
- Allow replacement with only folder_tree set — src/decide_restore_tests.rs::only_rebased_to_or_only_folder_tree_set_is_still_the_same_join
- Return StatePresent for a different commit — src/decide_restore_tests.rs::another_paused_join_is_state_present
- Return StatePresent for a different written flag — src/decide_restore_tests.rs::another_paused_join_is_state_present
- Return StatePresent for a different request ref — src/decide_restore_tests.rs::another_paused_join_is_state_present
- Return StatePresent for a different path list — src/decide_restore_tests.rs::another_paused_join_is_state_present
- Protect another join’s completed state — src/decide_restore_tests.rs::a_finished_state_of_another_join_is_state_present
- Return Git on request ref lookup failure — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures["ref lookup"]
- Return StateRead for an unreadable existing file — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures["unreadable"]
- Keep a corrupt existing file and return StateCorrupt — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures["corrupt"]
- Return StateWrite when saving the recorded pause fails — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures["write"]

## settle_receipts

- Overlay matched paths from onto — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["a matched path is settled"]
- Leave unmatched conflicts untouched without Git calls — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["no matched path: unchanged and no git call"]
- Return a clean input unchanged without Git calls — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["a clean merge: unchanged and no git call"]
- Report a path as settled even if absent from onto — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["a path onto has no entry for is still passed and listed settled"]
- Settle a rename source and both destinations — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["rename/rename: the source and both targets settled"]
- Return Clean when every conflict settles — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["all settled is Clean"]
- Return only residual conflicts on the settled tree — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["some left is Conflicted with only those, on the settled tree"]
- Keep the original conflict and settle nothing on overlay refusal — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["refused: unchanged, nothing settled"]
- Propagate an overlay Git failure unchanged — src/settle_in_tests.rs::settle_in_takes_matched_conflicted_paths_from_onto["a git failure is Git"]
- Use the actual receipt bytes from onto — tests/receipts/main.rs::settle_receipts_takes_onto
- Delete a receipt absent from onto — tests/receipts/main.rs::settle_receipts_removes_deleted_onto
- Keep the original conflict and settle nothing when onto holds a folder at a matched path — tests/receipts/main.rs::settle_receipts_keeps_conflict_when_onto_holds_a_folder
- Propagate failure to read the onto tree for a matched conflict — src/settle_receipts_tests.rs::matched_conflict_reports_onto_commit_read_failure

## write_conflicted_files

- Select blob paths for writing — src/classify_conflicted_tests.rs::a_blob_is_written
- Report an absent entry separately — src/classify_conflicted_tests.rs::no_entry_is_absent
- Classify a commit at the requested path as a gitlink — src/classify_conflicted_tests.rs::a_commit_naming_the_file_is_a_gitlink
- Match a gitlink path containing spaces and quotes — src/classify_conflicted_tests.rs::a_path_with_a_space_and_quotes_is_a_gitlink
- Rewrite the marked bytes if the written flag was not saved — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Skip the absent version in a delete/modify conflict — tests/resolution/unusual_paths.rs::delete_modify_conflict_with_absent_version_is_skipped_then_deleted_without_reverting_unrelated_zone_work
- Propagate a failed tree lookup rather than skipping the path — tests/resolution/unusual_paths.rs::a_non_gitlink_git_error_is_not_swallowed_by_first_write_classification
- Keep the failed lookup’s exit status and stderr — tests/resolution/unusual_paths.rs::a_non_gitlink_git_error_is_not_swallowed_by_first_write_classification
- Propagate a blob write failure as Git — src/write_conflicted_files_tests.rs::blob_write_failure_is_a_git_error

## Join::new

- Keep the git and the file system it was given — src/join_new_tests.rs::keeps_the_git_and_the_file_system_it_was_given
- Keep the log it was given — src/join_new_tests.rs::keeps_the_git_and_the_file_system_it_was_given

## Join::replay_mapped

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — crates/wuji-api/src/contract/join_ops/replay_mapped_checks_onto_before_tip.rs::replay_mapped_checks_onto_before_tip
- Answer TipMissing naming a tip ref the git lacks — crates/wuji-api/src/contract/join_ops/replay_mapped_refuses_a_missing_tip.rs::replay_mapped_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip is the base — crates/wuji-api/src/contract/join_ops/replay_mapped_empty_range_is_clean.rs::replay_mapped_empty_range_is_clean
- Map each commit to its replayed commit, oldest first, the last to the Clean tip — tests/replay_mapped/main.rs::clean_range_of_two_maps_each_commit_to_its_replayed_commit_and_the_last_to_the_tip
- Map only the commits before a conflict and name the conflicted commit and the remaining range — tests/replay_mapped/main.rs::conflict_at_the_second_of_three_maps_only_the_first_and_matches_replays_conflict
- Settle a receipt conflict from onto and map the source to the Clean tip — tests/receipts/mapped.rs::replay_mapped_settling_conflict
- Report a receipt settled by successive commits once — tests/receipts/mapped.rs::replay_mapped_settling_deduplicates

## Join::replay_mapped_by_id

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_checks_onto_before_tip.rs::replay_mapped_by_id_checks_onto_before_tip
- Answer TipMissing naming a tip id the git lacks — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_refuses_a_missing_tip.rs::replay_mapped_by_id_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip is the base — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_empty_range_is_clean.rs::replay_mapped_by_id_empty_range_is_clean
- Map each source to its running tip and keep a commit that was empty at its source — tests/replay_mapped/main.rs::by_id_chain_keeps_source_empty_and_maps_each_running_tip
- Map only the commits before a conflict and name the conflicted commit and the remaining range — tests/replay_mapped/main.rs::by_id_conflict_maps_only_preceding_commits
- Settle a receipt conflict from onto and map the source to the Clean tip — tests/receipts/mapped.rs::replay_mapped_by_id_settling_conflict
- Report a receipt settled by successive commits once — tests/receipts/mapped.rs::replay_mapped_by_id_settling_deduplicates

## Join::settle_receipts

- Answer a Clean outcome as given with nothing settled — crates/wuji-api/src/contract/join_ops/clean_receipts_are_unchanged.rs::clean_receipts_are_unchanged

## Join::replay_mapped_continued

- Answer as replay_mapped_continued_settling (owner: wuji-api's "## JoinOps::replay_mapped_continued" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/replay_mapped_continued_settling_tests.rs::conflicted_merge_commit_is_rejected

## Join::resolved_commit_of

- Answer as resolved_commit_of (owner: wuji-api's "## JoinOps::resolved_commit_of" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/resolved_commit_of_tests.rs::commit_read_and_write_failures_are_git_errors

## Join::continue_line

- Answer as continue_line (owner: wuji-api's "## JoinOps::continue_line" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/continue_line_tests.rs::continue_line_only_line_commits

## Join::replay_range_start_with_origin

- Answer as replay_range_start_with_origin (owner: wuji-api's "## JoinOps::replay_range_start_with_origin" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops; that row also names replay_range_start_with_origin_keeps_the_start_for_an_unrelated_origin and replay_range_start_with_origin_propagates_an_ancestry_failure) — src/replay_range_start_with_origin_tests.rs::replay_range_start_with_origin_returns_none_for_an_unrelated_zone

## Join::read_marked_files

- Answer as read_marked_files (owner: wuji-api's "## JoinOps::read_marked_files" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/read_marked_files_tests.rs::a_link_to_a_directory_reports_a_file_read_error

## Join::write_conflicted_files

- Answer as write_conflicted_files (owner: wuji-api's "## JoinOps::write_conflicted_files" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/write_conflicted_files_tests.rs::blob_write_failure_is_a_git_error

## Join::absorb

These rows name tests of absorb and of the helpers it calls; none runs through Join::absorb.

- Record the actor, time, key and one move from the old request tip to the rewritten tip — src/absorbing/absorb_op_tests.rs::every_field_is_set
- Fold a replacement into the one commit that last touched its lines, and this test's other rows under absorb — src/absorbing/hunk_home_tests.rs::each_hunk_goes_to_its_one_rewritable_commit_or_is_left_with_why
- Consider individual hunks for two files, and this test's other rows under absorb — src/absorbing/kind_why_tests.rs::only_two_files_or_two_executable_files_are_not_left_whole
- Keep the original bytes when no hunks apply — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_none_is_old
- Applying all selected changes yields the new bytes — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_all_is_new
- Applying only the first hunk leaves the second unchanged — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_first_of_two
- Applying only the second hunk leaves the first unchanged — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_second_of_two
- Remove only the deleted lines — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_deletion
- Append an insertion at end of file — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_insertion_at_end
- Preserve an unterminated final line — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_last_line_without_newline
- Include a newly added final newline — src/absorbing/lines/apply_hunks_tests.rs::apply_hunks_last_line_gains_newline
- Base lines have no request owner without later versions — src/absorbing/lines/line_origins_tests.rs::line_origins_no_versions_is_base
- Inserting lines leaves surviving base lines unowned — src/absorbing/lines/line_origins_tests.rs::line_origins_base_line_keeps_none
- Track each surviving line across successive versions — src/absorbing/lines/line_origins_tests.rs::line_origins_three_versions
- Give a replacement to its latest editor — src/absorbing/lines/line_origins_tests.rs::line_origins_replaced_line_takes_later_commit
- Discard deleted line origins — src/absorbing/lines/line_origins_tests.rs::line_origins_deleted_line_is_gone
- Attribute recreated lines to the recreating commit — src/absorbing/lines/line_origins_tests.rs::line_origins_deleted_then_recreated
- Keep numbered commit identities on both sides of an untouched base line — src/absorbing/lines/line_origins_tests.rs::line_origins_numbered_commits
- Report a replacement at its one-based new line — src/absorbing/lines/new_side_tests.rs::new_side_replace
- Report the new start and inserted line count — src/absorbing/lines/new_side_tests.rs::new_side_insertion
- Report deletion at the top as zero start and zero count — src/absorbing/lines/new_side_tests.rs::new_side_deletion_at_top
- Report an interior deletion after the preceding line with zero count — src/absorbing/lines/new_side_tests.rs::new_side_deletion_in_middle
- Matching trees pass verification, and this test's other rows under absorb — src/absorbing/mismatch_answer_tests.rs::only_differing_trees_answer_mismatch_with_their_paths
- Allow text on both sides, and this test's other rows under absorb — src/absorbing/text_why_tests.rs::a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text
- Rewrite the three commits as a chain and report their folds, and this test's other rows under absorb — tests/absorb/main.rs::absorb_rewrites_three_commits_preserving_metadata_and_records_one_op
- Leave an insertion between distinct owners without moving the request — tests/absorb/main.rs::absorb_leaves_insertion_between_different_commit_origins
- Retry without a conflicting earlier fix and fold the independent one — tests/absorb/main.rs::absorb_leaves_conflicting_earlier_fix_but_folds_another
- Return OwnMerge without moving either ref or logging — tests/absorb/main.rs::absorb_refuses_an_own_merge_without_moving_refs_or_logging
- Never rewrite a commit already held by the zone — tests/absorb/main.rs::absorb_does_not_fold_into_commits_already_in_zone
- Return RequestMissing for an absent request, and this test's other rows under absorb — tests/absorb/main.rs::absorb_refuses_a_missing_request_or_zone_ref_without_logging
- Return a replay error for a parentless commit during rewrite — src/absorbing/absorb_tests.rs::absorb_refuses_a_parentless_home_during_rewrite
- Propagate Git failures during selection, and this test's other rows under absorb — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures
- Propagate a refused operation without reporting a successful fold — tests/absorb/main.rs::absorb_refused_by_the_op_log_moves_no_ref_and_logs_nothing
- Answer as absorb with the log Join holds (owner: wuji-api's "## JoinOps::absorb" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures

## Join::absorb_checkout

These rows name tests of absorb_checkout and of the helpers it calls; none runs through Join::absorb_checkout.

- Answer as absorb_checkout with the log Join holds (owner: wuji-api's "## JoinOps::absorb_checkout" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/absorbing/absorb_tests.rs::absorb_propagates_selection_and_planning_git_failures["checkout selection"]

## Join::check_restore_join_state

These rows name tests of check_restore_join_state and of the helpers it calls; none runs through Join::check_restore_join_state.

- Reject a non-resolve operation before reading state — src/restore_refusal_tests.rs::not_a_resolve_op_from_the_record_passes_through_before_any_read_or_step
- Reject corrupt recorded state before reading the file — src/restore_refusal_tests.rs::recorded_state_corrupt_from_the_record_passes_through_before_any_read_or_step
- Validate the supplied operation rather than another record — src/restore_refusal_tests.rs::the_record_decider_receives_the_op_passed
- Read the file once when the decision is Write, and this test's other rows under check_restore_join_state — src/restore_refusal_tests.rs::the_state_file_is_read_exactly_once_for_each_step
- Propagate StateRead without deciding a restore step — src/restore_refusal_tests.rs::a_state_read_error_passes_through_before_any_step
- Propagate StateCorrupt without deciding a restore step — src/restore_refusal_tests.rs::a_state_corrupt_error_passes_through_before_any_step
- Compare the recorded state against an absent file, and this test's other rows under check_restore_join_state — src/restore_refusal_tests.rs::the_step_gets_the_state_read_as_existing_and_the_records_state_as_recorded
- Name the file that blocks restoration — src/restore_refusal_tests.rs::state_present_is_refused_at_the_path_read
- Allow a restore that would write — src/restore_refusal_tests.rs::write_is_ok
- Allow a restore that would change nothing — src/restore_refusal_tests.rs::already_restored_is_ok
- An absent file permits writing — src/restore_state_step_tests.rs::no_file_is_write
- An exact match is already restored — src/restore_state_step_tests.rs::a_file_holding_the_recorded_state_is_already_restored
- Allow replacement of this resolve’s finished state — src/restore_state_step_tests.rs::the_undone_resolves_own_finished_state_is_write
- Allow replacement with only the final tip saved, and this test's other rows under check_restore_join_state — src/restore_state_step_tests.rs::only_rebased_to_or_only_folder_tree_set_is_write
- Protect another pause with a different paused commit, and this test's other rows under check_restore_join_state — src/restore_state_step_tests.rs::another_paused_join_is_state_present
- Protect the finished state of a different join — src/restore_state_step_tests.rs::another_joins_finished_state_is_state_present
- Ignore stored resolutions only when the cleared state matches the record — src/restore_state_step_tests.rs::a_finished_state_holding_resolutions_is_write_for_the_undone_resolve_only
- Return Git when the folder’s git directory cannot be located — src/check_restore_join_state_tests.rs::missing_git_directory_is_a_git_error
- Answer as check_restore_join_state (owner: wuji-api's "## JoinOps::check_restore_join_state" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/check_restore_join_state_tests.rs::missing_git_directory_is_a_git_error

## Join::join_on_base_with_origin

These rows name tests of join_on_base_with_origin_settling and of the helpers it calls; none runs through Join::join_on_base_with_origin.

- Return already joined before checking the empty request tree — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["a"]
- Refuse an empty partner-based request without moving anything — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["b"]
- Refuse an empty request when its recorded partner has entered the zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["b-dropped"]
- Refuse an empty request on an unchanged zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["c-still"]
- Refuse an empty request on a moved zone — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["c-moved"]
- Retain the joined answer when there are no commits since the base — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["keep"]
- Join onto the unchanged zone when no commits follow the partner merge — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows["no-commits-on-partners"]
- Return already joined with a partner record — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["a"]
- Refuse an empty partner-based request without moving anything — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["b"]
- Refuse an empty request when its recorded partner has entered the zone — tests/partner_base/nothing_to_join.rs::partner_form_nothing_to_join_rows["b-dropped"]
- Return already joined without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["a"]
- Refuse an empty request on an unchanged zone without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["c-still"]
- Refuse an empty request on a moved zone without partners — tests/partner_base/nothing_to_join.rs::partner_free_form_nothing_to_join_rows["c-moved"]

- Already joined takes priority over replay, and this test's other rows under join_on_base_with_origin_settling — src/decide_base_join_tests.rs::decides_each_rule_in_order
- Record the zone move before the request move with both original tips — src/zone_request_op_tests.rs::every_field_is_set_with_the_zone_move_first
- Move only the request when the zone already equals the result — src/zone_request_op_tests.rs::zone_already_at_to_moves_only_the_request
- Distinct operation IDs give distinct combined move keys — src/zone_request_op_tests.rs::calls_differing_only_in_op_id_have_different_keys
- Use recorded partners when names are empty and tips unchanged — tests/partner_base/empty_names.rs::empty_names_join_unchanged_recorded_partners
- Refresh moved recorded partners even when names are empty — tests/partner_base/empty_names.rs::empty_names_rebase_with_moved_recorded_partner
- Join to the zone with no remerge when names come in another order, and record the base before with partners in record order — tests/partner_base/partner_order.rs::partner_order_reordered_names_zone_join
- Remerge with the record's partners first in record order, then new ones in caller order — tests/partner_base/partner_remerge_order.rs::partner_remerge_order_keeps_record_order
- Join own commits to an unchanged zone and move both refs in one operation — tests/partner_base/main.rs::unchanged_base_joins_own_commits_to_zone_in_one_operation
- Rebase onto the rebuilt base after a partner moves, and this test's other rows under join_on_base_with_origin_settling — tests/partner_base/main.rs::moved_partner_rebases_or_refuses_conflicting_partners
- Pause a conflicting replay on the rebuilt partner base — tests/partner_base/main.rs::moved_partner_replay_conflict_resolves_with_new_base
- Drop a set partner that holds own work and is in the zone from the base — tests/partner_base/set_partners.rs::set_partner_holding_own_work_and_in_the_zone_is_dropped_from_the_base
- Remerge a set request its resolve left on the next named join, and keep the partners at that pause's resolve — tests/partner_base/set_partners.rs::set_request_left_by_its_resolve_remerges_and_its_next_resolve_keeps_the_partners
- Join only the request's own diff onto the zone, sole parent the zone tip, when its set partner is unmoved — tests/partner_base/set_partners.rs::set_request_partner_unmoved_join_takes_only_own_diff_onto_the_zone
- Pause a conflicting replay of an unchanged base onto the zone tip without moving a ref — tests/partner_base/main.rs::unchanged_base_resolve_conflicting_on_the_rebuilt_merge_leaves_the_partners
- Without partners return the plain fast-forward answer — tests/partner_base/main.rs::no_partners_returns_the_plain_join_fast_forward_answer
- Report the substitution of a zone for a partner holding own work and retain every commit — tests/partner_base/partner_side.rs::join_with_own_work_in_partner_keeps_every_commit
- Add a named partner to a plain recorded base — tests/partner_base/partner_side.rs::join_with_adds_partner_to_plain_record
- Record both bases after a partner rebase — tests/partner_base/recorded_base.rs::partner_rebase_records_bases
- Record both bases after a plain rebase with a known base — tests/partner_base/recorded_base.rs::plain_rebase_records_bases
- Record both bases after a combined move — tests/partner_base/recorded_base.rs::zone_join_records_bases
- Use the zone receipt when rebuilding a moved partner and list the settled path — tests/receipts/partners.rs::join_on_base_with_origin_settling_remerges_moved_partner
- Exclude origin commits and replay only request work — tests/replay_origin/main.rs::join_on_base_with_origin_settling_replays_only_request_commits
- Do not replay published zone work below the recorded base — tests/replay_range/main.rs::published_zone_commits_below_record_base_are_not_replayed
- Do not replay fast-forwarded work a second time — tests/replay_range/main.rs::fast_forwarded_request_commits_are_not_replayed_twice
- Use the merge base when the recorded base is unrelated — tests/replay_range/main.rs::unrelated_record_base_falls_back_to_merge_base
- Write a compact base followed by an empty partner list, and this test's other rows under join_on_base_with_origin_settling — src/encode_request_base_tests.rs::encode_request_base_writes_base_then_partners_with_no_whitespace
- Name a missing zone before reading partner sides, and this test's other rows under join_on_base_with_origin_settling — src/join_on_base_with_origin_settling_tests.rs::join_on_base_errors
- Answer as join_on_base_with_origin_settling with the log Join holds (owner: wuji-api's "## JoinOps::join_on_base_with_origin" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/join_on_base_with_origin_settling_tests.rs::nothing_to_join_rows

## Join::make_partner_merge

These rows name tests of make_partner_merge_settling and of the helpers it calls; none runs through Join::make_partner_merge.

- Settle a later receipt from the zone and retain other conflicts — src/merge_partner_in_tests.rs::later_conflict_takes_receipts_from_the_zone_and_leaves_other_conflicts
- Identical inputs give the same partner merge, and this test's other rows under make_partner_merge_settling — tests/partner_base/main.rs::partner_merge_is_deterministic_and_omits_ancestors
- Report the conflicting partner and files without moving refs or writing state — tests/partner_base/main.rs::partner_merge_conflict_refuses_without_moving_refs_or_writing_state
- Keep the zone receipt when merging p1 then p2 — tests/receipts/partners.rs::make_partner_merge_zone_then_p1_p2
- Keep the zone receipt when merging p2 then p1 — tests/receipts/partners.rs::make_partner_merge_zone_then_p2_p1
- Restore the zone receipt on a later conflict even after a clean first merge — tests/receipts/partners.rs::make_partner_merge_restores_zone_after_clean_first_partner
- Reject a missing zone tip before inspecting partners, and this test's other rows under make_partner_merge_settling — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases
- Answer as make_partner_merge_settling (owner: wuji-api's "## JoinOps::make_partner_merge" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/make_partner_merge_settling_tests.rs::make_partner_merge_cases

## Join::overlap

These rows name tests of overlap and of the helpers it calls; none runs through Join::overlap.

- No requests give no pairs — src/pair_overlaps_tests.rs::no_requests_give_no_pairs
- One request gives no pair — src/pair_overlaps_tests.rs::one_request_gives_no_pairs
- Disjoint changes give no pairs — src/pair_overlaps_tests.rs::two_disjoint_requests_give_no_pairs
- Return one pair with the shared path — src/pair_overlaps_tests.rs::two_requests_sharing_one_path_give_one_pair_with_that_path
- Exclude the non-overlapping third request — src/pair_overlaps_tests.rs::of_three_requests_only_the_overlapping_pair_is_listed
- Emit all three pairs in name order for a shared path — src/pair_overlaps_tests.rs::a_path_changed_by_all_three_gives_three_pairs_in_name_order
- Exclude requests without changed paths — src/pair_overlaps_tests.rs::a_request_with_no_changed_files_never_appears
- Sort shared paths and remove duplicates — src/pair_overlaps_tests.rs::shared_paths_come_out_ascending_and_each_once
- Order a slash before a dash — src/pair_overlaps_tests.rs::a_slash_path_comes_before_a_dash_path_in_path_order
- Order pair members by name even for reversed input — src/pair_overlaps_tests.rs::input_in_reverse_name_order_gives_the_same_pairs_first_before_second
- Combine repeated names and never pair them with themselves — src/pair_overlaps_tests.rs::a_repeated_name_is_merged_and_never_paired_with_itself
- Keep the same pair order for input order 0, 1, 2, 3, and this test's other rows under overlap — src/pair_overlaps_tests.rs::every_order_of_the_input_gives_the_same_answer
- Return every same-path pair with exact paths independent of request order — tests/overlap/mod.rs::every_same_path_pair_names_the_requests_and_exact_paths_independent_of_input_order
- Compare each request to its own base — tests/overlap/mod.rs::disjoint_requests_use_each_callers_base_and_empty_or_unchanged_requests_add_no_pair
- Use the supplied snapshot tip rather than the branch tip — tests/overlap/mod.rs::supplied_snapshot_commit_finds_unsaved_overlap_while_request_branch_tip_does_not
- Match both ends of a rename including spaces and newlines — tests/overlap/mod.rs::a_rename_overlaps_both_its_old_and_new_path_including_spaces_and_newlines
- Preserve refs, dirty index, work files and repository files across repeats — tests/overlap/mod.rs::overlap_and_repeat_preserve_all_refs_dirty_index_work_files_and_repository_files
- Return Git instead of partial results for a missing base, and this test's other rows under overlap — tests/overlap/mod.rs::missing_base_and_missing_tip_are_typed_git_refusals_not_partial_overlap_answers
- Answer as overlap (owner: wuji-api's "## JoinOps::overlap" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/pair_overlaps_tests.rs::no_requests_give_no_pairs

## Join::overlap_for

These rows name tests of overlap_for and of the helpers it calls; none runs through Join::overlap_for.

- Return the named pair with its shared path — src/pair_overlaps_for_tests.rs::one_overlap_gives_that_pair_with_the_shared_path
- Return no pair for disjoint paths — src/pair_overlaps_for_tests.rs::no_overlap_gives_no_pairs
- Place the named request first when it sorts first — src/pair_overlaps_for_tests.rs::a_named_request_sorting_first_is_the_first_of_its_pair
- Place the named request second when it sorts second — src/pair_overlaps_for_tests.rs::a_named_request_sorting_second_is_the_second_of_its_pair
- Return only the named request’s pairs in order — src/pair_overlaps_for_tests.rs::several_others_give_only_the_named_requests_pairs_in_order
- Combine repeated entries for the named request — src/pair_overlaps_for_tests.rs::repeated_entries_of_the_named_request_are_merged
- Combine repeated entries for another request into one pair — src/pair_overlaps_for_tests.rs::repeated_entries_of_another_request_are_merged_into_one_pair
- An unknown name gives no pairs — src/pair_overlaps_for_tests.rs::a_name_not_among_the_requests_gives_no_pairs
- Empty input gives no pairs — src/pair_overlaps_for_tests.rs::no_requests_give_no_pairs
- A named request without changes gives no pairs — src/pair_overlaps_for_tests.rs::a_named_request_with_no_changed_files_gives_no_pairs
- Exclude unchanged peers — src/pair_overlaps_for_tests.rs::another_request_with_no_changed_files_never_appears
- Return distinct shared paths in path order with slash before dash — src/pair_overlaps_for_tests.rs::shared_paths_come_out_once_each_in_path_order_slash_before_dash
- Keep the same named pairs for input order 0, 1, 2, 3, 4, and this test's other rows under overlap_for — src/pair_overlaps_for_tests.rs::every_order_of_the_input_gives_the_same_answer
- Match filtering all pairs by name with an unchanged peer, and this test's other rows under overlap_for — src/pair_overlaps_for_tests.rs::the_answer_is_pair_overlaps_filtered_to_the_named_request
- Propagate the first failed changed-files lookup even for an unselected request — src/overlap_for_tests.rs::failed_lookup_for_an_unselected_request_is_reported
- Answer as overlap_for (owner: wuji-api's "## JoinOps::overlap_for" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/overlap_for_tests.rs::failed_lookup_for_an_unselected_request_is_reported

## Join::cut_partner_side

These rows name tests of cut_partner_side and of the helpers it calls; none runs through Join::cut_partner_side.

- Keep the named request tip even after its zone advances — src/cut_partner_side_tests.rs::named_side_never_follows_the_zone_past_the_request
- Accept a pin reachable from the exact zone, and this test's other rows under cut_partner_side — src/cut_partner_side_tests.rs::pin_must_be_a_commit_on_an_exact_zone_or_request_branch
- Return no side without asking git for a ref name, HEAD, or abbreviated pin, and this test's other rows under cut_partner_side — src/cut_partner_side_tests.rs::cut_partner_side_answers_none_for_invalid_and_unknown_pins
- Report ZoneMissing for an unpinned missing zone — src/cut_partner_side_tests.rs::cut_partner_side_names_an_unpinned_missing_zone
- Propagate failures listing request refs — src/cut_partner_side_tests.rs::cut_partner_side_propagates_a_request_ref_listing_failure
- Answer as cut_partner_side (owner: wuji-api's "## JoinOps::cut_partner_side" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/cut_partner_side_tests.rs::cut_partner_side_answers_none_for_invalid_and_unknown_pins

## Join::partner_side

These rows name tests of partner_side and of the helpers it calls; none runs through Join::partner_side.

- Use the zone for a missing branch, and this test's other rows under partner_side — src/decide_partner_side_tests.rs::decides_each_rule_in_order
- Use the request branch tip for a live partner — tests/partner_base/partner_side.rs::request_branch_tip
- Report joined or gone when the branch disappears — tests/partner_base/partner_side.rs::request_branch_gone
- Report joined or gone when the zone holds its tip — tests/partner_base/partner_side.rs::request_branch_joined
- Explain the zone substitution for own work — tests/partner_base/partner_side.rs::request_branch_holds_own_work
- At cut keep a branch containing own work — tests/partner_base/partner_side.rs::cut_does_not_apply_own_work_rule
- Explain the zone substitution for malformed trailers — tests/partner_base/partner_side.rs::request_branch_unreadable
- At cut keep a branch with unreadable trailers — tests/partner_base/partner_side.rs::cut_does_not_apply_unreadable_rule
- Use the zone tip for a zone partner — tests/partner_base/partner_side.rs::zone_partner_tip
- Name a missing partner zone — src/partner_side_tests.rs::partner_side_names_a_missing_zone
- Propagate a Git error reading trailers rather than treating it as a malformed change ID — src/partner_side_tests.rs::partner_side_propagates_a_trailer_read_failure
- Answer as partner_side (owner: wuji-api's "## JoinOps::partner_side" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/partner_side_tests.rs::partner_side_names_a_missing_zone

## Join::paused_join

These rows name tests of paused_join and of the helpers it calls; none runs through Join::paused_join.

- Return None for a missing state file — tests/paused_join.rs::no_state_file_answers_none
- Return the paused commit and current round’s files — tests/paused_join.rs::a_valid_state_answers_its_commit_and_this_rounds_files
- Report StateCorrupt and keep malformed state — tests/paused_join.rs::a_corrupt_state_is_state_corrupt_and_kept
- Report StateRead for non-UTF-8 state — tests/paused_join.rs::a_non_utf8_state_is_state_read
- Report StateRead for a directory in place of the file — tests/paused_join.rs::a_directory_in_place_of_the_state_is_state_read
- Distinguish the paused commit from a later request tip — tests/real_join.rs::paused_join_answers_the_paused_commit_and_the_later_request_tip
- Read the pause produced by a real join — tests/real_join.rs::a_join_paused_on_a_conflict_is_answered_by_paused_join
- Decode every field of a complete state — src/state_codec/decode_join_state_tests.rs::hand_written_text_reads_into_every_field
- Accept empty lists, false and null fields — src/state_codec/decode_join_state_tests.rs::empty_arrays_false_and_null_read_back
- Accept state without its trailing newline — src/state_codec/decode_join_state_tests.rs::the_trailing_newline_is_optional
- Reject reordered keys — src/state_codec/decode_join_state_tests.rs::keys_out_of_order_are_refused
- Reject a missing tree, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::a_missing_key_is_refused
- Require all_files — src/state_codec/decode_join_state_tests.rs::a_text_missing_all_files_is_refused
- Require folder_tree — src/state_codec/decode_join_state_tests.rs::a_text_missing_folder_tree_is_refused
- Reject a malformed folder tree ID — src/state_codec/decode_join_state_tests.rs::a_folder_tree_that_is_not_an_object_id_is_refused
- Reject a short object ID, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::a_bad_object_id_is_refused
- Reject trailing space, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::trailing_junk_is_refused
- Reject a quoted Boolean, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::a_boolean_that_is_not_true_or_false_is_refused
- Reject whitespace between a key and its value, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::whitespace_and_malformed_arrays_are_refused
- Decode escaped slashes, Unicode and surrogate pairs — src/state_codec/decode_join_state_tests.rs::escapes_encode_join_state_never_writes_are_read_as_json
- Explain an unknown string escape, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::a_string_that_cannot_be_read_is_refused_saying_why
- Read state without base keys as no base, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::the_base_keys_read_into_the_base_and_their_absence_into_none
- Name the failing byte for a truncated base key, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::a_truncated_or_misordered_base_key_is_refused_naming_its_byte
- Round-trip no current base with no prior base, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_reads_back_to_the_state
- Read the prior base after current base keys, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::the_base_before_keys_read_after_the_base_keys_or_alone_and_are_refused_before_them
- Read resolution pairs without bases, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::the_resolutions_key_reads_into_the_list_and_its_absence_into_none
- Round-trip a single first-time resolution, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::encode_join_state_output_with_resolutions_reads_back_to_the_state
- Reject an empty resolutions array, and this test's other rows under paused_join — src/state_codec/decode_join_state_tests.rs::an_empty_or_bad_resolutions_array_is_refused
- Answer as paused_join (owner: wuji-api's "## JoinOps::paused_join" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — tests/paused_join.rs::no_state_file_answers_none

## Join::put_back_resolutions

These rows name tests of put_back_resolutions and of the helpers it calls; none runs through Join::put_back_resolutions.

- Leave an already absent key alone, and this test's other rows under put_back_resolutions — src/decide_put_back_tests.rs::decides_each_step_from_the_pair_and_the_entry_now
- Decode a pair of SHA-1 IDs, and this test's other rows under put_back_resolutions — src/resolution/decode_resolution_value_tests.rs::an_encoded_pair_reads_back
- Read a hand-written resolution value as a key and two blob positions, and this test's other rows under put_back_resolutions — src/resolution/decode_resolution_value_tests.rs::a_hand_written_value_reads_into_the_pair
- Name the corrupt resolution for an empty key, and this test's other rows under put_back_resolutions — src/resolution/decode_resolution_value_tests.rs::a_bad_key_or_value_is_refused_naming_the_value
- Ignore the unrelated value join_state, and this test's other rows under put_back_resolutions — src/resolution/decode_resolution_value_tests.rs::another_values_name_is_none
- Return no pairs for an empty record, and this test's other rows under put_back_resolutions — src/resolution/resolution_pairs_of_tests.rs::resolution_pairs_of_decodes_every_resolution_value_in_order
- Remove a newly recorded entry and do nothing on repeat, and this test's other rows under put_back_resolutions — tests/resolution/put_back.rs::put_back_resolutions_restores_or_keeps_entries_and_repeats
- Put back both rounds’ resolutions in recorded order, and this test's other rows under put_back_resolutions — tests/resolution/put_back.rs::two_resolve_rounds_record_in_order_and_put_back_both
- Report StateWrite for a removal failure other than not found, and this test's other rows under put_back_resolutions — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance
- Answer as put_back_resolutions (owner: wuji-api's "## JoinOps::put_back_resolutions" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/put_back_resolutions_tests.rs::put_back_errors_and_concurrent_disappearance

## Join::release_partners

These rows name tests of release_partners_settling and of the helpers it calls; none runs through Join::release_partners.

- Record a release operation with its key, actor, time, zone side and request move — src/release_op_tests.rs::every_field_is_set
- Replay own commits onto the first parent and remove partners — tests/partner_base/release.rs::release_with_own_commits
- Move a request without own commits back to the zone side — tests/partner_base/release.rs::release_without_own_commits
- Report conflicted files without moving refs — tests/partner_base/release.rs::conflicted_release_moves_nothing
- Return NotOnPartners without moving refs — tests/partner_base/release.rs::release_without_partners_moves_nothing
- Take the zone receipt on release and list the settled path — tests/receipts/partners.rs::release_partners_settling_takes_zone_receipt
- Reject a parentless partner base as RootCommit, and this test's other rows under release_partners_settling — src/release_partners_settling_tests.rs::release_partners_errors
- Answer as release_partners_settling with the log Join holds (owner: wuji-api's "## JoinOps::release_partners" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/release_partners_settling_tests.rs::release_partners_errors

## Join::resolve_on_base

These rows name tests of resolve_on_base_settling and of the helpers it calls; none runs through Join::resolve_on_base.

- Return NothingToResolve without state — src/decide_resolve_tests.rs::no_state_is_nothing_to_resolve
- Finish cleanup when the request already reached the saved tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_already_there_finishes
- Report StateStale for a different request tip — src/decide_resolve_tests.rs::ref_moved_elsewhere_is_stale
- Report StateStale without an actual tip for a missing ref — src/decide_resolve_tests.rs::ref_gone_is_stale_with_no_actual
- Resume the saved move without reading markers when still at the original tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_still_at_the_request_tip_rebases_without_reading_markers
- Write the saved files before checking markers — src/decide_resolve_tests.rs::files_not_written_writes_the_state_tree_and_files_without_reading_markers
- Report only marked files in their original order — src/decide_resolve_tests.rs::marked_files_are_still_marked_and_only_those_in_order
- Continue with the caller tree after markers clear — src/decide_resolve_tests.rs::no_marks_left_continues_with_the_callers_tree
- Propagate a marker read failure — src/decide_resolve_tests.rs::a_marker_read_that_fails_is_returned_as_the_error
- Refuse a moved request before checking markers — src/decide_resolve_tests.rs::ref_moved_is_stale_without_reading_markers
- Refuse a saved move if the ref matches neither tip — src/decide_resolve_tests.rs::rebased_to_with_the_ref_elsewhere_is_stale
- Carry the saved folder tree through cleanup — src/decide_resolve_tests.rs::finish_carries_the_states_saved_folder_tree
- Carry the saved folder tree through a resumed move — src/decide_resolve_tests.rs::rebase_carries_the_states_saved_folder_tree
- Start accumulated paths in round order — src/accumulate_paths_tests.rs::no_earlier_paths_gives_the_round_in_order
- Append new paths after earlier rounds — src/accumulate_paths_tests.rs::disjoint_rounds_keep_earlier_first_then_the_round
- Do not re-add a path from an earlier round — src/accumulate_paths_tests.rs::a_path_seen_in_an_earlier_round_is_not_added_again
- Include a repeated path once per accumulated list — src/accumulate_paths_tests.rs::a_repeat_within_the_round_is_listed_once
- Keep accumulated paths across an empty round — src/accumulate_paths_tests.rs::an_empty_round_leaves_the_earlier_paths
- Keep earlier conflict paths and append new paths once on another pause — src/after_replay_tests.rs::a_later_round_pause_keeps_the_earlier_paths_then_adds_its_new_ones_once
- Carry both bases across a pause, and this test's other rows under resolve_on_base_settling — src/after_replay_tests.rs::a_pause_given_a_base_and_a_base_before_keeps_both_and_a_clean_replay_still_rebases
- Overlay all rounds’ resolved paths on the original request tree — src/resolved_folder_tree_tests.rs::builds_the_old_tips_tree_with_every_rounds_paths_from_the_callers_tree
- Name a path from an earlier round that became a folder — src/resolved_folder_tree_tests.rs::an_earlier_rounds_path_that_became_a_folder_is_refused_naming_it
- Keep the saved merge base and partners, and this test's other rows under resolve_on_base_settling — src/state_base_after_tests.rs::the_kept_base_else_onto_with_no_partners
- Put the resolved work on the partner merge rebuilt over onto and answer that base — tests/partner_base/resolve_keeps_partners.rs::unchanged_resolve_puts_the_resolved_work_on_the_rebuilt_merge
- Join the zone without the conflict after a resolve that kept the partners — tests/partner_base/resolve_keeps_partners.rs::next_join_with_unchanged_inputs_after_the_resolve_is_zone_joined
- Remerge onto a partner side moved after the resolve — tests/partner_base/resolve_keeps_partners.rs::partner_moved_after_the_resolve_remerges_onto_its_new_side
- Answer the paused base without a partner the moved zone holds — tests/partner_base/resolve_keeps_partners.rs::partner_the_moved_zone_holds_is_dropped_and_resolve_answers_the_paused_base
- Stand on onto and carry the conflicting partner and files when the rebuilt merge conflicts — tests/partner_base/resolve_keeps_partners.rs::rebuilt_merge_conflicting_leaves_the_partners_then_the_named_join_is_partners_conflicted
- End on onto with no partners when the remerge dropped every partner — tests/partner_base/resolve_keeps_partners.rs::remerge_that_dropped_every_partner_resolves_onto_the_zone_with_none
- Make no merge and keep the tip for a plain or a moved-case pause — src/resolve_partner_merge_tests.rs::resolve_partner_merge_makes_no_merge_outside_the_unchanged_case
- Remerge onto a zone tip moved after the resolve — tests/partner_base/resolve_keeps_partners.rs::zone_moved_after_the_resolve_remerges_onto_the_new_zone_tip
- Finish a resolve killed before or after its final op with the rebuilt merge, recorded once — tests/partner_base/resolve_keeps_partners.rs::resolve_resumed_after_a_kill_answers_the_rebuilt_merge
- Finish a resumed resolve whose saved tip is on onto without the merge on the rebuilt merge with the partners, and this test's other rows under resolve_on_base_settling — src/resume_rebase_tests.rs::resolve_resuming_a_pre_merge_rebased_to_finishes_on_the_rebuilt_merge
- Finish on the rebuilt merge with its partners and remove the state file when the saved tip stands on that merge, and this test's other rows under resolve_on_base_settling — src/resume_finish_tests.rs::resume_finish_answers_the_saved_tip_and_the_base_it_stands_on
- Answer a failed state file removal as its error — src/resume_finish_tests.rs::resume_finish_answers_a_failed_state_removal_as_its_error
- Record absence for a new resolution, and this test's other rows under resolve_on_base_settling — src/add_resolution_pair_tests.rs::a_key_is_added_or_takes_the_new_after
- Write ordered zone partners after folder_tree, and this test's other rows under resolve_on_base_settling — src/state_codec/encode_join_state_tests.rs::a_base_and_its_partners_follow_folder_tree_in_order
- Write the prior base after folder_tree without a current base, and this test's other rows under resolve_on_base_settling — src/state_codec/encode_join_state_tests.rs::a_base_before_follows_the_base_keys_or_folder_tree
- Write resolution strings last with key, before and after, and this test's other rows under resolve_on_base_settling — src/state_codec/encode_join_state_tests.rs::resolutions_are_written_last_as_key_before_after_strings
- Write a SHA-1 resolution with exactly one newline, and this test's other rows under resolve_on_base_settling — src/resolution/encode_resolution_tests.rs::writes_the_hex_and_one_newline
- Record a resolution-prefixed key with the two IDs, and this test's other rows under resolve_on_base_settling — src/resolution/encode_resolution_value_tests.rs::a_pair_is_its_key_after_the_prefix_and_its_two_blobs
- Record the saved tree as one folder_tree value — src/folder_tree_values_tests.rs::a_folder_tree_is_one_pair_named_folder_tree
- Reject a saved rebased_to without folder_tree and name both fields — src/folder_tree_values_tests.rs::no_folder_tree_is_refused_naming_rebased_to_and_folder_tree
- Record base_before then base_after as encoded request bases — src/base_values_tests.rs::base_values_is_base_before_then_base_after
- Record the pause without a trailing newline and clear the final tip and folder tree — src/join_state_value_tests.rs::a_rebased_state_is_recorded_with_rebased_to_and_folder_tree_null_and_no_newline
- Preserve the recorded text when both final fields were already clear — src/join_state_value_tests.rs::a_state_already_without_them_gives_the_same_text
- Recover the pre-move pause from a finished state, and this test's other rows under resolve_on_base_settling — src/join_state_value_tests.rs::the_value_decodes_to_the_state_with_both_cleared
- Reject a non-UTF-8 path when recording the pause — src/join_state_value_tests.rs::a_conflicted_path_that_is_not_utf8_is_the_error
- Exclude resolution pairs from the recorded pause itself — src/join_state_value_tests.rs::a_state_holding_resolutions_is_recorded_without_them
- Finish a partner replay conflict with its new base — tests/partner_base/main.rs::moved_partner_replay_conflict_resolves_with_new_base
- Stand on onto and list each partner of the merge with the replay's files when the resolved work conflicts on the rebuilt merge — tests/partner_base/main.rs::unchanged_base_resolve_conflicting_on_the_rebuilt_merge_leaves_the_partners
- Record both bases after a partner resolve — tests/partner_base/recorded_base.rs::partner_resolve_records_bases
- Record both bases after a plain resolve — tests/partner_base/recorded_base.rs::plain_resolve_records_bases
- Record the folder tree on the completed operation — tests/real_join.rs::a_completed_resolve_records_folder_tree_on_its_final_op
- Use the current run’s matcher on continuation — tests/receipts/resolve.rs::resolve_on_base_settling_uses_current_matcher
- Leave a later receipt conflicted without a matcher — tests/receipts/resolve.rs::resolve_on_base_settling_without_matcher_conflicts
- Retry after saving the tip without replaying or moving twice — tests/resolution/interrupted.rs::a_refused_final_op_after_rebased_to_is_saved_repeats_without_replaying_or_moving_twice
- Finish cleanup on repeat after the ref moved without moving it again — tests/resolution/interrupted.rs::a_failed_state_removal_after_the_ref_moved_finishes_on_repeat_without_another_move
- Return every round’s resolved paths over the original tip — tests/resolution/folder_trees.rs::two_round_resolution_returns_every_rounds_paths_over_old_tip
- Keep the pause when an earlier path becomes a directory — tests/resolution/folder_trees.rs::earlier_round_path_becoming_a_folder_refuses_the_final_handoff_and_keeps_the_pause
- Return the same durable folder tree after final state removal fails — tests/resolution/folder_trees.rs::a_failed_state_removal_after_the_final_two_round_op_repeats_the_same_folder_tree_from_durable_state
- Refuse missing state without changing history, and this test's other rows under resolve_on_base_settling — tests/resolution/outcomes.rs::missing_corrupt_and_unreadable_state_refuse_without_moving_history
- Write conflict files on the first run without moving refs, and this test's other rows under resolve_on_base_settling — tests/resolution/outcomes.rs::first_write_repeat_markers_then_clean_resolve_commits_only_conflicted_paths_and_one_op
- Chain remaining commits from the resolution rather than onto — tests/resolution/outcomes.rs::two_remaining_commits_chain_from_the_resolved_start_not_the_original_onto
- Save a new pause at a later conflict, and this test's other rows under resolve_on_base_settling — tests/resolution/outcomes.rs::a_later_conflict_saves_new_pause_and_continuing_it_preserves_the_resolved_start
- Refuse a directory in the caller tree even when marker scanning skipped it — tests/resolution/outcomes.rs::real_directory_marker_skip_still_refuses_a_folder_in_the_callers_tree_before_committing
- Check onto before using an invalid caller tree — tests/resolution/outcomes.rs::missing_onto_is_named_before_overlay_or_commit_even_with_an_invalid_caller_tree
- Keep state and local work when the request moves, and this test's other rows under resolve_on_base_settling — tests/resolution/outcomes.rs::changed_or_deleted_request_ref_is_stale_with_state_and_all_local_work_kept
- Record resolution values from two rounds in order — tests/resolution/put_back.rs::two_resolve_rounds_record_in_order_and_put_back_both
- Retain resolution values when retrying a refused final operation — tests/resolution/put_back.rs::repeat_after_refused_final_op_keeps_resolution_values
- Name wuji-join.json when the join state cannot be written — tests/resolution/unusual_paths.rs::resolve_reports_the_unwritable_join_state_path
- Resolve a path containing quotes, backslashes and escaped controls, and this test's other rows under resolve_on_base_settling — tests/resolution/unusual_paths.rs::real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve
- Delete the absent version in a delete/modify conflict without reverting unrelated zone work — tests/resolution/unusual_paths.rs::delete_modify_conflict_with_absent_version_is_skipped_then_deleted_without_reverting_unrelated_zone_work
- Report StateRemove on cleanup failure after moving the ref, and this test's other rows under resolve_on_base_settling — src/resolve_on_base_settling_tests.rs::resolve_reports_ref_read_and_post_move_cleanup_failures
- Report StateWrite when replacing a resolution entry fails — src/resolve_on_base_settling_tests.rs::resolve_reports_resolution_entry_write_failure
- Answer as resolve_on_base_settling with the log Join holds (owner: wuji-api's "## JoinOps::resolve_on_base" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/resolve_on_base_settling_tests.rs::resolve_reports_ref_read_and_post_move_cleanup_failures

## Join::restore_join_state

These rows name tests of restore_join_state and of the helpers it calls; none runs through Join::restore_join_state.

- Read the pause recorded by a completed single-move resolve — src/recorded_join_state_tests.rs::a_resolves_final_op_gives_the_recorded_state
- Accept a valid recorded state when the move names the new tip, and this test's other rows under restore_join_state — src/recorded_join_state_tests.rs::a_good_op_gives_the_recorded_state_whatever_its_moves_new_value
- Return NotAResolveOp for another operation kind — src/recorded_join_state_tests.rs::another_kind_is_not_a_resolve_op
- Reject an intent as unfinished, and this test's other rows under restore_join_state — src/recorded_join_state_tests.rs::an_intent_or_failed_op_is_not_a_resolve_op
- Reject an operation with two moves, and this test's other rows under restore_join_state — src/recorded_join_state_tests.rs::two_moves_or_none_is_not_a_resolve_op
- Reject a record without values — src/recorded_join_state_tests.rs::no_values_is_not_a_resolve_op
- Reject a lone folder_tree value — src/recorded_join_state_tests.rs::a_plain_joins_op_with_only_folder_tree_is_not_a_resolve_op
- Use the first recorded join_state — src/recorded_join_state_tests.rs::the_first_of_two_join_state_values_is_taken
- Report the decoder’s reason for corrupt recorded state — src/recorded_join_state_tests.rs::a_value_that_does_not_decode_is_corrupt_with_the_decoders_reason
- Reject recorded state containing a final tip, and this test's other rows under restore_join_state — src/recorded_join_state_tests.rs::a_recorded_rebased_to_or_folder_tree_is_corrupt
- Reject resolution pairs embedded in the recorded pause — src/recorded_join_state_tests.rs::a_recorded_state_with_resolutions_is_corrupt
- Require the recorded request ref to match the move — src/recorded_join_state_tests.rs::a_recorded_request_ref_other_than_the_moved_ref_is_corrupt
- Reject an old tip different from the paused request tip, and this test's other rows under restore_join_state — src/recorded_join_state_tests.rs::a_move_not_from_the_recorded_request_tip_is_corrupt
- Return RestoreStale when the ref has moved elsewhere — src/decide_restore_tests.rs::a_request_ref_elsewhere_is_stale
- Return RestoreStale without an actual tip when the ref is gone — src/decide_restore_tests.rs::a_request_ref_gone_is_stale_with_no_actual
- A moved or absent request takes priority over the exact pause, and this test's other rows under restore_join_state — src/decide_restore_tests.rs::stale_wins_over_every_existing_file
- Write the recorded pause when no file exists — src/decide_restore_tests.rs::no_file_is_write
- Return AlreadyRestored for an exact match — src/decide_restore_tests.rs::a_file_holding_the_recorded_state_is_already_restored
- Overwrite the undone resolve’s own finished state — src/decide_restore_tests.rs::the_undone_resolves_own_finished_state_is_overwritten
- Allow replacement with only rebased_to set, and this test's other rows under restore_join_state — src/decide_restore_tests.rs::only_rebased_to_or_only_folder_tree_set_is_still_the_same_join
- Return StatePresent for a different commit, and this test's other rows under restore_join_state — src/decide_restore_tests.rs::another_paused_join_is_state_present
- Protect another join’s completed state — src/decide_restore_tests.rs::a_finished_state_of_another_join_is_state_present
- Return Git on request ref lookup failure, and this test's other rows under restore_join_state — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures
- Answer as restore_join_state (owner: wuji-api's "## JoinOps::restore_join_state" No case row in crates/wuji-api/CONDITIONS.md; real-only, SPEC-api join_ops) — src/restore_join_state_tests.rs::restore_refuses_lookup_read_corrupt_and_write_failures

## Tests no condition names

- None

## Conditions no test checks

- cut_partner_side: Accept a reachable full 64-hex commit pin (owner gitio: git-memory makes only 40-hex ids)
- replay_mapped_by_id_settling: Propagate a failed tip lookup as Git rather than TipMissing (unnamed error path)
- replay_settling: Skip unavailable native replay and use the fallback tip (owner: the program's end-to-end tests, SPEC-join Wave 3)
- write_conflicted_files: Reject a non-blob commit error naming a different path (owner gitio: git-memory NotABlob naming another path)
