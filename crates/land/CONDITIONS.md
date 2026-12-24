# land conditions

## push_checkpoint

- Settle only open save-push intents for this remote and branch, in log order — src/backup/checkpoint_intent_closes_tests.rs::settles_only_open_matching_save_pushes_in_log_order
- Even before AlreadyThere, close matching intents Done if every ref landed or Failed with each mismatch and its remote id — tests/push_checkpoint_zit/checkpoint_cases.rs::open_intents_are_settled_before_an_already_there_answer
- Settle a rewrite intent using both the branch and kept ref on the remote — tests/push_checkpoint_zit/checkpoint_cases.rs::an_open_rewrite_intent_settles_from_both_refs
- Refuse branches outside the request namespace without pushing or recording an intent — tests/push_checkpoint_zit/checkpoint_cases.rs::a_branch_outside_req_is_refused_with_nothing_read_or_pushed
- An intent already open or done, and a branch outside refs/heads/req/<zone>/<request>, answer Failed naming it — src/backup/refused_checkpoint_tests.rs::names_what_was_refused
- Return AlreadyThere without opening an intent when the remote already holds the tip — tests/push_checkpoint_zit/checkpoint_cases.rs::first_push_fast_forward_and_repeat
- Lease a first push on branch absence and a fast-forward on the observed remote id — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip
- First pushes and fast-forwards return Pushed without a kept ref and close the remote intent Done — tests/push_checkpoint_zit/checkpoint_cases.rs::first_push_fast_forward_and_repeat
- Only the newest Done save-push for this remote and branch identifies the last verified checkpoint — src/backup/last_verified_checkpoint_tests.rs::only_the_newest_done_save_push_of_this_remote_and_branch_counts
- A rewrite returns Diverged if only an older checkpoint or a plain save matches the remote tip — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip
- Only request branches get a kept ref at refs/wuji/checkpoints/<zone>/<request>/<full remote id> — src/backup/kept_ref_tests.rs::keeps_only_request_branches_under_the_full_remote_id
- Lease a rewrite on the verified remote tip and create the kept ref only if absent; a verified R whose objects are absent here answers Diverged — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip, tests/push_checkpoint_zit/checkpoint_cases.rs::a_verified_checkpoint_missing_here_is_diverged_and_nothing_is_pushed
- A verified checkpoint missing here is Diverged, settles its intent Done and leaves the remote unchanged without opening a new intent — tests/push_checkpoint_zit/checkpoint_cases.rs::a_verified_checkpoint_missing_here_is_diverged_and_nothing_is_pushed
- A close failure after a verified push still answers Pushed and leaves the intent open until the next run's settle — tests/push_checkpoint_zit/checkpoint_cases.rs::a_close_failure_after_a_verified_push_still_answers_pushed
- An open intent is settled before the last verified checkpoint is read — tests/push_checkpoint_zit/checkpoint_cases.rs::an_unclosed_verified_push_is_settled_before_the_keep_decision
- Record the branch move first and the kept ref creation second in one save-push operation — src/backup/checkpoint_op_tests.rs::records_the_branch_and_the_kept_ref_in_push_order
- Replay moves the branch and preserves the previous checkpoint, and a repeat leaves the log and kept ref unchanged — tests/push_checkpoint_zit/checkpoint_cases.rs::replay_keeps_the_previous_checkpoint_and_repeat_is_idle
- Return Diverged with another clone’s unrelated tip without changing the remote or log — tests/push_checkpoint_zit/checkpoint_cases.rs::another_clone_moves_the_remote_and_diverges
- Return Pushed only when every accepted or up-to-date ref matches its expected id on the remote — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A missing or mismatched ref after an accepted push returns NotVerified with the remote branch id or none — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A stale lease or non-fast-forward refusal takes precedence and returns Diverged with the latest remote branch id — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- RemoteRefused reports the specific refusal rather than the generic atomic push failure — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A pre-receive refusal returns RemoteRefused and closes the intent Failed with the missing branch — owed by Nagatha's RIT (a real remote's pre-receive hook)
- A pre-push refusal returns LocalHookRefused with only the hook output and closes the intent Failed without refs — src/backup/error_checkpoint_tests.rs::follows_the_git_error_readings for the answer; the close Failed without refs is owed by the program's end-to-end (a real pre-push hook)
- Unreachable preserves git’s stderr and unclassified git errors return Failed with the error text — src/backup/error_checkpoint_tests.rs::follows_the_git_error_readings
- After an Unreachable result, retrying against the repaired remote pushes the same commit — tests/push_checkpoint_zit/checkpoint_cases.rs::unreachable_remote_can_be_retried_with_the_same_commit
