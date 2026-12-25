# oplog conditions

## acquire_lock_in

- A live earlier ticket without a lock returns Contended at the lock path with no removed guards, never a holder — tests/oplog/tickets.rs::live_predecessor_blocks_then_stale_ticket_is_removed[LockName::Folders]
- Behind a live ticket report only the lock file's actual holder and time — tests/oplog/tickets.rs::live_predecessor_blocks_then_stale_ticket_is_removed[LockName::Join("z".into())]
- Join, folders and folder respect their own queues even at zero wait and retire the caller's ticket on timeout — tests/oplog/tickets.rs::live_predecessor_blocks_then_stale_ticket_is_removed[LockName::Folder("a".into())]
- Remove dead, zombie and reused tickets before claiming, retiring the successful ticket — tests/oplog/tickets.rs::live_predecessor_blocks_then_stale_ticket_is_removed[LockName::Folders]
- Order earlier tickets by number then nonce and stop at the first live one — tests/oplog/tickets.rs::ticket_order
- Ignore unrelated locks and malformed ticket names — tests/oplog/tickets.rs::ticket_order
- Refuse ticket number overflow without publishing — tests/oplog/tickets.rs::ticket_errors[u64::MAX]
- Report nonce failure against the lock path — tests/oplog/tickets.rs::ticket_errors[2]
- A malformed predecessor refuses and retires the new ticket — tests/oplog/tickets.rs::ticket_errors[1]
- A fresh lock records pid, host spelling, key, time and optional start exclusively — tests/oplog/locks.rs::acquire_fresh_directory_refuses_live_holder_then_release_removes_file[LockName::Rename]
- Land, rename and oplog take no ticket and a live holder refuses immediately — tests/oplog/locks.rs::acquire_fresh_directory_refuses_live_holder_then_release_removes_file[LockName::Land]
- Reject an empty key without writing — tests/oplog/locks.rs::bad_record[("", holder(bad))]
- Reject an empty host without writing — tests/oplog/locks.rs::bad_record[("", LockRecord { host: bad.into(), ..holder("me") })]
- Reject a carriage return in the key without writing — tests/oplog/locks.rs::bad_record[("a\rb", holder(bad))]
- Reject a carriage return in the host without writing — tests/oplog/locks.rs::bad_record[("a\rb", LockRecord { host: bad.into(), ..holder("me") })]
- Reject a newline in the key without writing — tests/oplog/locks.rs::bad_record[("a\nb", holder(bad))]
- Reject a newline in the host without writing — tests/oplog/locks.rs::bad_record[("a\nb", LockRecord { host: bad.into(), ..holder("me") })]
- Take over a dead or zombie local holder and return the previous record — tests/oplog/locks.rs::staleness["node."]
- Compare local names ignoring ASCII case, root dot and single-label .local only — tests/oplog/locks.rs::staleness["NODE.local."]
- Other hosts stay held even for a locally dead pid — tests/oplog/locks.rs::staleness["node.org"]
- A live pid is stale only for known differing starts — tests/oplog/locks.rs::staleness[("node", Some(3), Alive(Some(4)), true)]
- Refuse a live or foreign takeover guard naming its holder — tests/oplog/locks.rs::takeover_guards["other"]
- A crash-left reap guard blocks removal of a stale guard — tests/oplog/locks.rs::takeover_guards[("Node", Dead, true, true)]
- Remove stale guards, return their records and retire guard and reap files — tests/oplog/locks.rs::takeover_guards[("Node", Dead, false, false)]
- Return and log a removed guard when the acquire then refuses a live replacement — tests/oplog/locks.rs::a_removed_guard_is_returned_and_can_be_logged_even_when_acquire_then_refuses
- Racing reapers return exactly one removed guard and one winner — tests/oplog/takeover_race.rs::racing_reapers_of_the_same_dead_guard_return_exactly_one_removal_and_one_winner
- Register one number above the largest ticket with a fresh padded nonce — tests/oplog/tickets.rs::bounded_wait[true]
- A bounded folder wait retries contention without naming a waiter — tests/oplog/tickets.rs::bounded_wait[false]
- A bounded folder wait notifies only once for a known holder — tests/oplog/tickets.rs::bounded_wait[true]

## release_lock_in

- Remove only the matching record — tests/oplog/locks.rs::acquire_fresh_directory_refuses_live_holder_then_release_removes_file[LockName::Oplog]
- A missing lock answers NotOurs with no holder — tests/oplog/locks.rs::acquire_fresh_directory_refuses_live_holder_then_release_removes_file[LockName::Land]
- A previous owner cannot release the replacement — tests/oplog/locks.rs::staleness["NODE.local."]

## lock_path_in

- Resolve all six names under the store's wuji/locks, including 100-byte names — tests/oplog/locks.rs::lock_paths[LockName::Join(max.clone())]
- Refuse invalid zones and folder ids as BadName before creating files — tests/oplog/locks.rs::lock_paths["a/b"]

## decode_lock_record

- Read four lines preserving host spelling and equals in keys — src/locks/decode_lock_record_tests.rs::decodes_literal[""]
- Read optional decimal start on line five — src/locks/decode_lock_record_tests.rs::decodes_literal["start=0\n"]
- Refuse missing newline, wrong fields, extra lines and invalid text fields — src/locks/decode_lock_record_tests.rs::refuses_malformed_text["pid=1\nhost=h\nkey=k\nsince=2"]
- Refuse noncanonical or overflowing numbers — src/locks/decode_lock_record_tests.rs::refuses_malformed_text["01"]

## new_change_id_in

- Encode the store's 128 random bits in order — tests/oplog/change_id.rs::new_change_id_in
- Return Random naming the entropy failure — tests/oplog/change_id.rs::new_change_id_in

## history_matches

- Match any exact moved ref, not prefixes or missing moves — src/history/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Ref("refs/heads/landing".into())]
- Match exact case-sensitive keys — src/history/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Key("LAND:A".into())]
- Match exact actors — src/history/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Actor("agent-a".into())]

## history_in

- Return matching records in log order and skip the torn tail when filtering by key — tests/oplog/history.rs::history_in[Key("k".into())]
- Return matching records in log order and skip the torn tail when filtering by actor — tests/oplog/history.rs::history_in[Actor("me".into())]
- Return matching records in log order and skip the torn tail when filtering by ref — tests/oplog/history.rs::history_in[Ref("refs/heads/z".into())]
- Return empty for no match — tests/oplog/history.rs::history_in[Key("missing".into())]
- Return empty for no log — tests/oplog/history.rs::history_in
- Refuse unreadable complete records even outside the filter — tests/oplog/history.rs::history_in

## read_wuji_trailers

- Read legacy change ID, zone and request fields — tests/oplog/old_trailers.rs::read_wuji_trailers["Mortar-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Zone: z\nMortar-Request: r"]
- Prefer Wuji fields when both spellings occur — tests/oplog/old_trailers.rs::read_wuji_trailers["Wuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Change-Id: abc\nWuji-Zone: z\nMortar-Zone: old\nWuji-Request: r\nMortar-Request: old"]
- Return ChangeId for a malformed ID — tests/oplog/old_trailers.rs::read_wuji_trailers
- Return Git on parser failure — tests/oplog/old_trailers.rs::read_wuji_trailers

## write_wuji_trailers

- Preserve the message and append the supplied Wuji fields — tests/oplog/old_trailers.rs::write_wuji_trailers
- Propagate a git write failure — tests/oplog/old_trailers.rs::write_wuji_trailers

## apply_in

- Append intent and done around one labelled ref transaction — tests/oplog/apply.rs::apply_persists_intent_then_done_and_same_key_moves_only_once
- Return the earlier done record for a repeated key without moving refs or appending — tests/oplog/apply.rs::apply_persists_intent_then_done_and_same_key_moves_only_once
- On a stale expected value move nothing and record the missing ref — tests/oplog/apply.rs::stale_apply_moves_nothing_and_records_ref_and_actual_value[false]
- On a stale expected value move nothing and record the ref and actual value — tests/oplog/apply.rs::stale_apply_moves_nothing_and_records_ref_and_actual_value[true]
- Refuse empty names before intent — tests/oplog/ref_names.rs::apply_refuses_a_name_outside_refs_before_writing_an_intent[""]
- Refuse non-full names before intent — tests/oplog/ref_names.rs::apply_refuses_a_name_outside_refs_before_writing_an_intent["heads/a"]
- Refuse NUL names before intent — tests/oplog/ref_names.rs::apply_refuses_a_name_outside_refs_before_writing_an_intent["refs/a\0b"]
- Refuse git-invalid double-dot names before intent — tests/oplog/ref_names.rs::apply_refuses_a_name_outside_refs_before_writing_an_intent["refs/heads/a..b"]
- Refuse git-invalid .lock suffix names before intent — tests/oplog/ref_names.rs::apply_refuses_a_name_outside_refs_before_writing_an_intent["refs/b.lock"]
- A git transaction error leaves only intent; an append failure prevents the move — tests/oplog/apply.rs::writer_errors
- Wait a bounded time for a live log holder, then name it without writing — tests/oplog/oplog_lock.rs::a_live_oplog_holder_past_the_bound_refuses_the_writer_naming_it
- Log takeover of a dead oplog holder before writing — tests/oplog/oplog_lock.rs::a_dead_oplog_holder_is_taken_over_and_logged_before_the_writer

## append_op_record_in

- Write one plain line without values or remote in an empty log — tests/oplog/public_appenders.rs::plain_lines[""]
- Write one plain line without values or remote after separating a torn tail — tests/oplog/public_appenders.rs::plain_lines["{"]
- Write one plain line without values or remote without adding a second separator after a torn line — tests/oplog/public_appenders.rs::plain_lines["{\n"]
- Refuse a held log without writing — tests/oplog/public_appenders.rs::append_past_bound_refuses_naming_holder_without_writing[append_op_record_in(f.memory.store(), &record)]

## append_valued_record_in

- Omit empty values — tests/oplog/public_appenders.rs::valued_lines[vec![]]
- Write caller pairs in order — tests/oplog/public_appenders.rs::valued_lines[pairs()]
- Refuse a held log without writing — tests/oplog/public_appenders.rs::append_past_bound_refuses_naming_holder_without_writing[append_valued_record_in(f.memory.store(), &record, &pairs())]

## find_done_record

- Pick the first done for the exact key — src/apply/find_done_record_tests.rs::finds_the_done_record_with_the_key[5]
- Empty log, other keys, intents and failures yield none — src/apply/find_done_record_tests.rs::finds_the_done_record_with_the_key[3]

## find_local_done_in (wuji_types, as oplog uses it)

- Answer the first done record with the key and no remote mark, passing over remote, failed, intent and key-prefix records — src/apply/find_local_done_tests.rs

## new_op_id_in

- Include clock and pid as 0-1-; distinguish successive calls at one instant — tests/oplog/apply.rs::ids[0]
- Include clock and pid as ff-2a-; distinguish successive calls at one instant — tests/oplog/apply.rs::ids[255]

## open_remote_intent_in

- Write only a marked intent, no local transaction — tests/oplog/remote_intents.rs::open_remote_intent_writes_one_marked_intent_and_moves_no_ref
- Reject a name outside refs before opening — tests/oplog/remote_intents.rs::bad_ref_name_is_bad_move_and_writes_nothing["heads/main"]
- Reject a name containing two consecutive dots before opening — tests/oplog/remote_intents.rs::bad_ref_name_is_bad_move_and_writes_nothing["refs/a..b"]
- Return the last open remote intent for the key without appending — tests/oplog/remote_verdict.rs::done_wins_over_an_open_marked_intent_with_the_key[vec![&a, &b]]
- A matching done wins even over an open intent — tests/oplog/remote_verdict.rs::done_wins_over_an_open_marked_intent_with_the_key[vec![&done, &b]]
- Failed, unmarked open and unrelated records do not prevent opening — tests/oplog/remote_verdict.rs::done_wins_over_an_open_marked_intent_with_the_key[vec![&a, &failed]]

## takeover_op

- No takeover gives no op — src/apply/takeover_op_tests.rs::a_takeover_gives_the_logged_op
- Name new holder and previous pid, host and key without moves — src/apply/takeover_op_tests.rs::a_takeover_gives_the_logged_op

## with_lock_in

- Hold during work, release on success or failure — tests/oplog/with_lock.rs::work_observes_the_named_lock_and_success_or_work_error_always_releases_it[(false, false)]
- Work errors outrank release errors — tests/oplog/with_lock.rs::work_observes_the_named_lock_and_success_or_work_error_always_releases_it[(true, true)]
- Land refuses a live holder immediately — tests/oplog/with_lock.rs::folders_waits_or_land_refuses_with_live_holder[LockName::Land]
- Rename refuses a live holder immediately — tests/oplog/with_lock.rs::folders_waits_or_land_refuses_with_live_holder[LockName::Rename]
- Join waits 600 seconds for a live holder — tests/oplog/with_lock.rs::folders_waits_or_land_refuses_with_live_holder[LockName::Join("x".into())]
- Folders waits 120 seconds for a live holder — tests/oplog/with_lock.rs::folders_waits_or_land_refuses_with_live_holder[LockName::Folders]
- A single folder waits 120 seconds for a live holder — tests/oplog/with_lock.rs::folders_waits_or_land_refuses_with_live_holder[LockName::Folder("x".into())]
- Log removed guards then takeover before work — tests/oplog/with_lock.rs::removed_guard_is_logged_before_takeover_and_work_when_the_acquire_wins
- Logging failure prevents work and releases the lock — tests/oplog/with_lock.rs::logging_failure

## with_lock_waiting_in

- Honour a zero queue deadline without running work or releasing the holder — tests/oplog/with_lock.rs::explicit_wait[Duration::ZERO]
- Honour a 31 ms queue deadline without running work or releasing the holder — tests/oplog/with_lock.rs::explicit_wait[Duration::from_millis(31)]

## with_lock_notifying_in

- Do not report the holder when refusing immediately — tests/oplog/with_lock.rs::notify[Duration::ZERO]
- Report the holder once when waiting — tests/oplog/with_lock.rs::notify[Duration::from_millis(61)]
- Run and release when the holder departs during the wait — tests/oplog/with_lock.rs::folders_waits_for_live_holder_then_runs_and_releases

## clear_dead_locks_in

- With no lock files, only held locks' files, or stray files, answer Ok and empty and touch nothing — src/locks/clear_dead_locks_in_tests.rs::empty_held_and_stray_files_are_untouched
- Remove every dead lock with its takeover guard, reap guards and tickets, answer their file names sorted, and leave no claim behind — src/locks/clear_dead_locks_in_tests.rs::dead_files_are_sorted_and_claims_do_not_remain
- A live or other-host holder, a live ticket or a live reap guard answers Held naming the lock, and a live takeover guard answers TakeoverInProgress, with nothing removed — src/locks/clear_dead_locks_in_tests.rs::live_or_remote_records_refuse_without_removing_anything
- An unreadable lock, ticket, takeover guard or reap guard answers Malformed naming that file, with nothing removed — src/locks/clear_dead_locks_in_tests.rs::malformed_records_refuse_before_deletion
- A taker that appears between judging and removal stops every removal and releases this call's claims — src/locks/clear_dead_locks_in_tests.rs::racing_taker_stops_all_removals_and_releases_claims
- On a disk that keeps case, a live case variant of a held or dead lock is its own lock and answers Held — src/locks/clear_dead_locks_in_tests.rs::case_variants_are_two_locks_on_a_case_keeping_disk
- On a disk that keeps case, two dead case variants are both removed, each as its own lock — src/locks/clear_dead_locks_in_tests.rs::dead_case_variants_are_both_removed_on_a_case_keeping_disk
- A held lock's files are skipped under any spelling the disk treats as the same file — src/locks/clear_dead_locks_in_tests.rs::a_held_lock_is_skipped_under_any_spelling_the_disk_ignores
- A dead ticket is removed and answered under its exact listed name — src/locks/clear_dead_locks_in_tests.rs::a_dead_ticket_is_listed_and_removed_under_its_exact_name

## clear_dead_locks

- With no locks folder, answer Ok and empty without creating it — tests/oplog/clear_dead_locks.rs::clear_dead_locks_with_no_locks_folder_returns_empty_without_creating_it
- A live holder answers Held with the dead lock left in place; once it is released, a second call removes the dead lock and answers its file name — tests/oplog/clear_dead_locks.rs::clear_dead_locks_refuses_a_live_holder_before_removing_any_dead_lock

## judge_lock

- Each of the lock's own files is sorted by its kind: a dead lock, reap guard or ticket goes into the dead list, a dead takeover guard is also answered as the guard, and another lock's or a stray file is left out — src/locks/judge_lock_tests.rs::judge_lock_sorts_each_member_kind
- A file named as ignored is left out of the dead list — src/locks/judge_lock_tests.rs::judge_lock_sorts_each_member_kind
- A dead ticket is listed under its exact name, uppercase nonce included, on a disk that keeps case and on one that ignores it — src/locks/judge_lock_tests.rs::judge_lock_sorts_each_member_kind
- On a disk that keeps case, a case variant's files are judged as their own lock: they never enter another spelling's dead list, and the variant's own live ticket answers Held naming the variant — src/locks/judge_lock_tests.rs::judge_lock_sorts_each_member_kind

## claim_clear_guard

- When the guard is one of the judged dead files, under its own spelling or one the disk treats as the same, answer None and write nothing — src/locks/claim_clear_guard_tests.rs::claim_clear_guard_claims_or_stands_aside
- A free guard is written with the caller's record and answered as a claim — src/locks/claim_clear_guard_tests.rs::claim_clear_guard_claims_or_stands_aside
- A guard already held answers TakeoverInProgress with its holder; a refused write with nothing readable answers Contended naming the lock; both clear the earlier claims — src/locks/claim_clear_guard_tests.rs::claim_clear_guard_claims_or_stands_aside

## same_lock_file

- Identical names are the same file; names that differ other than by case are not; a case variant is the same file only when its exact spelling is not listed and the disk reads that spelling — src/locks/same_lock_file_tests.rs::same_lock_file_lets_the_disk_decide

## lock_member_kind

- Answer the lock's own lock file, takeover guard, reap guard and ticket (uppercase nonce included) by kind, and None for another lock's file, a stray name or a ticket with a signed number — src/locks/lock_member_kind_tests.rs::lock_member_kind_names_this_locks_files
- A case variant is a member only when the disk treats its exact spelling as the same file — src/locks/lock_member_kind_tests.rs::lock_member_kind_names_this_locks_files

## ticket_order

- Read the number and the 32-hex-digit nonce, in either case, after the last `.wait-`; any other shape answers None — src/locks/ticket_order_tests.rs::ticket_order_parses_the_number_and_nonce

## orders

- List the order of each of this lock's tickets, uppercase nonce included, and nothing for another lock's files, the lock's other files, or a ticket with a signed number or nonce — src/locks/orders_tests.rs::orders_lists_this_locks_tickets
- A case-variant ticket counts only on a disk that treats it as the lock's own file; with tickets under both spellings on a disk that keeps case, only the exact one counts — src/locks/orders_tests.rs::orders_lists_this_locks_tickets

## apply_with_values_in

- Preserve caller values in intent, done and outcome — tests/oplog/values.rs::apply_with_values_writes_intent_and_done_carrying_the_values[false]
- Preserve values on stale failure — tests/oplog/values.rs::apply_with_values_writes_intent_and_done_carrying_the_values[true]
- A repeated key returns the earlier record and its values — tests/oplog/values.rs::apply_with_values_writes_intent_and_done_carrying_the_values[false]
- A repeat after recovery returns the recovered record and original values without a second write — tests/oplog/values_recover.rs::recovered_repeat

## intent_record

- Copy the caller and every move without a result — src/store/intent_record_tests.rs::intent_holds_every_planned_move
- Allow an empty move list — src/store/intent_record_tests.rs::op_with_no_moves_gives_intent_with_no_moves

## encode_marked_record

- Encode a single line preserving an unmarked intent — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[(push(OpPhase::Intent, None), Vec::new(), None)]
- Encode a single line preserving a refusal with an escaped newline — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::StepRefused { why: "a\nb".into() }))]
- Encode a single line preserving a stale result with no actual value — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::Stale { refname: "refs/x".into(), actual: None }))]
- Encode a single line preserving an intent with a remote — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[(push(OpPhase::Intent, None), Vec::new(), Some("origin"))]
- Encode a single line preserving a move and its folder tree value — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[moved.clone()]
- Encode a single line preserving a move, escaped values and remote text — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[moved]
- Encode a single line preserving a NotMoved result, duplicate pairs and an empty remote — src/store/marked/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::NotMoved { refs: Vec::new() }))]
- Omit absent remote and empty values — src/store/marked/encode_marked_record_tests.rs::a_mark_goes_after_the_values
- Place a supplied remote last — src/store/marked/encode_marked_record_tests.rs::a_mark_goes_after_the_values

## read_marked_log_in

- Missing or empty log has no records — tests/oplog/marked_lines.rs::read_marks
- Keep optional remote and values in file order including a complete final line — tests/oplog/marked_lines.rs::read_marks
- Skip and number cut JSON and UTF-8 anywhere — tests/oplog/marked_lines.rs::read_marks[1]
- Refuse malformed fields, marks, JSON and invalid UTF-8 by line — tests/oplog/marked_lines.rs::bad_lines[read_marked_log_in(store).unwrap_err()]
- Propagate log read failures — tests/oplog/marked_lines.rs::read_error

## read_op_log_in

- Read without locking, dropping values and marks but keeping torn line numbers — tests/oplog/marked_lines.rs::plain
- Refuse unreadable lines — tests/oplog/marked_lines.rs::bad_lines[read_op_log_in(store).unwrap_err()]

## read_valued_log_in

- Keep ordered pairs, default absent values to empty and retain torn lines — tests/oplog/marked_lines.rs::valued
- Reject malformed values and unreadable lines — tests/oplog/marked_lines.rs::bad_lines[read_valued_log_in(store).unwrap_err()]

## read_ref_value

- Full name returns its value or absence — tests/oplog/ref_names.rs::full_name
- Report a git refusal as Git — tests/oplog/ref_names.rs::full_name

## apply_protected_in

- Refuse a protected rewind without writing — tests/oplog/protection.rs::protected_rewind_sideways_unrelated_and_delete_are_refused_before_any_intent[root]
- Refuse a protected sideways move without writing — tests/oplog/protection.rs::protected_rewind_sideways_unrelated_and_delete_are_refused_before_any_intent[side]
- Refuse a protected move to an unrelated commit without writing — tests/oplog/protection.rs::protected_rewind_sideways_unrelated_and_delete_are_refused_before_any_intent[f.commit(&[], "other")]
- Refuse a protected deletion without writing — tests/oplog/protection.rs::protected_rewind_sideways_unrelated_and_delete_are_refused_before_any_intent[Oid::parse(&"0".repeat(40)).unwrap()]
- Permit creation, same value, fast-forward and unprotected rewind — tests/oplog/protection.rs::protected_create_and_fast_forward_apply_while_unprotected_refs_can_rewind["advance"]
- Return done on repeat before checking protection — tests/oplog/protection.rs::protected_create_and_fast_forward_apply_while_unprotected_refs_can_rewind["unprotected"]

## apply_protected_with_values_in

- Refuse a name outside refs as a bad move — tests/oplog/protected_values.rs::protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes
- Refuse a protected rewind without writing — tests/oplog/protected_values.rs::protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes[root]
- Refuse a protected sideways move without writing — tests/oplog/protected_values.rs::protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes[side]
- Refuse a protected move to an unrelated commit without writing — tests/oplog/protected_values.rs::protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes[f.commit(&[], "other")]
- Refuse a protected deletion without writing — tests/oplog/protected_values.rs::protected_values_bad_name_rewind_sideways_and_delete_are_refused_without_writes[Oid::parse(&"0".repeat(40)).unwrap()]
- Preserve caller values on fast-forward and return them on repeat — tests/oplog/protected_values.rs::protected_values_fast_forward_moves_ref_and_records_values

## apply_protected_with_step_in

- Run the step after intent and before the transaction — tests/oplog/protected_step.rs::protected_step_runs_between_intent_and_transaction
- Hold oplog through the step and record caller values — tests/oplog/protected_step.rs::protected_step_runs_between_intent_and_transaction
- On step failure write a failed step-refused record with values, move nothing and return the step error — tests/oplog/protected_step.rs::protected_step_failure_closes_intent_and_returns_the_error[false]
- Return the step error even if writing its failed record also fails — tests/oplog/protected_step.rs::protected_step_failure_closes_intent_and_returns_the_error[true]
- A repeated done key returns its old values and runs no step — tests/oplog/protected_step.rs::protected_step_runs_between_intent_and_transaction
- Refuse a protected rewind before intent or step — tests/oplog/protected_step.rs::protected_step_refusals_precede_intent_and_step[root]
- Refuse a protected sideways move before intent or step — tests/oplog/protected_step.rs::protected_step_refusals_precede_intent_and_step[side]
- Refuse a protected move to an unrelated commit before intent or step — tests/oplog/protected_step.rs::protected_step_refusals_precede_intent_and_step[f.commit(&[], "other")]
- Refuse a protected deletion before intent or step — tests/oplog/protected_step.rs::protected_step_refusals_precede_intent_and_step[Oid::parse(&"0".repeat(40)).unwrap()]
- Refuse a bad name before intent or step — tests/oplog/protected_step.rs::protected_step_refusals_precede_intent_and_step["refs/a..b"]

## recover_in

- Close a local intent done when every changing ref is at new — tests/oplog/recovery.rs::recover_in
- Close a local intent failed when no changing ref is at new — tests/oplog/recovery.rs::recover_in
- Skip remote and closed intents; settle local ones in log order even across torn lines — tests/oplog/recovery.rs::recover_in
- Keep mixed intents open, report the first and still settle later intents — tests/oplog/recovery.rs::a_true_mix_of_changing_moves_is_refused_with_every_actual_value
- On an empty store write no log records — tests/oplog/recovery.rs::recover_in
- Refuse an unreadable line anywhere before settling anything — tests/oplog/recovery.rs::recover_in
- Preserve the original intent's values when closing a completed transaction after interruption — tests/oplog/values_recover.rs::recovered_repeat

## close_intent_in

- Done appends Moved retaining the remote mark and values — tests/oplog/recovery.rs::close_intent_in[IntentClose::Done]
- Failed appends NotMoved naming only the supplied refs, including absences — tests/oplog/recovery.rs::close_intent_in[IntentClose::Failed { refs: refs.clone() }]
- Unknown and already closed ids answer NotOpen without writing — tests/oplog/recovery.rs::close_intent_in["missing"]

## recovery_close_valued

- Done keeps ordered values and stamps the closing time and Moved — src/recover/recovery_close_valued_tests.rs::done_closes_as_done_moved_keeping_the_values_in_order
- Failed keeps ordered values and records actual refs as NotMoved — src/recover/recovery_close_valued_tests.rs::failed_closes_as_failed_not_moved_keeping_the_values_in_order
- Mixed refuses with the id, key and actual refs — src/recover/recovery_close_valued_tests.rs::mixed_is_the_mixed_refusal_naming_op_key_and_refs

## open_intent_in

- Skip torn lines and other ids to return the newest matching intent's moves — tests/oplog/open_intent_tail.rs::open_intent_tail_matches_whole_log["open"]
- Done, failed and unknown ids answer none — tests/oplog/open_intent_tail.rs::open_intent_tail_matches_whole_log["done"]
- Refuse unreadable lines met before the match without a line number — tests/oplog/open_intent_tail.rs::open_intent_tail_stops_before_early_malformed_line
- Stop at the match without reading older unreadable lines — tests/oplog/open_intent_tail.rs::open_intent_tail_stops_before_early_malformed_line

## check_restore_ref_names

- Accept full valid names — tests/oplog/restore_ref_names.rs::a_well_formed_full_name_passes
- Name the bad move for empty, NUL or non-refs names — tests/oplog/restore_ref_names.rs::the_first_refused_name_after_a_good_one_is_named["refs/heads/nu\0l"]
- Name the first ref refused by git's format check — tests/oplog/restore_ref_names.rs::the_first_refused_name_after_a_good_one_is_named["refs/heads/a..b"]

## find_undo_target

- Select the last done op matching any whole name, including an undo — src/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/a", "refs/b"])]
- Ignore intent and failed records — src/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/a"])]
- No match or empty scope gives none — src/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/ab"])]

## plan_restore

- Use the last done value through the closing record — src/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left[("pivot", vec![now(MAIN, Some(C)), now(MAIN, Some(A))], vec![mv(MAIN, Some(C), B)])]
- Without an earlier move use the first later done move's old value — src/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left[("pivot", vec![now(OTHER, Some(B))], vec![mv(OTHER, Some(B), ZERO)])]
- Plan creates and deletions, omitting duplicates and unchanged values — src/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left["failed"]
- Refuse an unknown id even without refs — src/undo/plan_restore_tests.rs::unknown_op_even_with_nothing_current
- Name a ref with no known value — src/undo/plan_restore_tests.rs::value_unknown_for_one_ref

## local_records_in

- Drop remote-marked records, open and closed, and keep local records in log order — src/undo/local_records_in_tests.rs::local_records_in_keeps_local_records_in_log_order

## undo_in

- Reverse the last done op touching the scope as one repeat-safe operation — tests/oplog/undo_restore.rs::undo_reverses_create_update_and_delete_as_one_op_and_repeat_does_not_redo_it
- NothingToUndo names the unmatched scope — tests/oplog/undo_restore.rs::undo_reverses_create_update_and_delete_as_one_op_and_repeat_does_not_redo_it
- Refuse a later logged move naming op and actor — tests/oplog/undo_restore.rs::undo_refuses_after_a_logged_foreign_move_naming_target_mover_and_actor[foreign.as_str()]
- Refuse an unlogged move without attributing it — tests/oplog/undo_restore.rs::undo_refuses_after_a_logged_foreign_move_naming_target_mover_and_actor[""]
- Refuse to undo evidence ref creation by evidence-record before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-record", (false, true))]
- Refuse to undo evidence ref deletion by evidence-record before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-record", (true, false))]
- Refuse to undo evidence ref movement by evidence-record before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-record", (true, true))]
- Refuse to undo evidence ref creation by evidence-fetched before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-fetched", (false, true))]
- Refuse to undo evidence ref deletion by evidence-fetched before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-fetched", (true, false))]
- Refuse to undo evidence ref movement by evidence-fetched before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("evidence-fetched", (true, true))]
- Refuse to undo evidence ref creation by join before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("join", (false, true))]
- Refuse to undo evidence ref deletion by join before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("join", (true, false))]
- Refuse to undo evidence ref movement by join before writing — tests/oplog/evidence_refs.rs::undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind[("join", (true, true))]
- Allow a similar prefix outside evidence — tests/oplog/undo_restore.rs::undo_reverses_create_update_and_delete_as_one_op_and_repeat_does_not_redo_it
- Refuse a protected backward move — tests/oplog/undo_restore.rs::undo_reverses_create_update_and_delete_as_one_op_and_repeat_does_not_redo_it
- Pass over remote-marked records when choosing the op, checking for a repeat and naming a later mover — tests/oplog/undo_restore_remote.rs::undo_and_restore_pass_over_a_remote_marked_record_of_the_same_ref
- Keep the undone op's values on its Done record and write no values on the undo's own record — tests/oplog/values.rs::undo_keeps_the_ops_values_on_its_done_record

## restore_in

- Restore selected refs to their values at the op in one repeat-safe operation — tests/oplog/undo_restore.rs::restore_updates_creates_and_deletes_to_the_checkpoint_as_one_repeat_safe_op
- Refuse a malformed ref before writing — tests/oplog/restore_ref_names.rs::restore_refuses_a_refused_name_with_the_log_and_refs_unchanged
- Refuse evidence ref deletion during restore before writing — tests/oplog/evidence_refs.rs::restore_refuses_to_delete_an_evidence_ref_created_after_the_checkpoint[(false, true)]
- Refuse evidence ref creation during restore before writing — tests/oplog/evidence_refs.rs::restore_refuses_to_delete_an_evidence_ref_created_after_the_checkpoint[(true, false)]
- Refuse evidence ref movement during restore before writing — tests/oplog/evidence_refs.rs::restore_refuses_to_delete_an_evidence_ref_created_after_the_checkpoint[(true, true)]
- Read a ref's value as of the op only from records without the remote mark, leaving the remote-marked record unchanged — tests/oplog/undo_restore_remote.rs::undo_and_restore_pass_over_a_remote_marked_record_of_the_same_ref
- Answer UnknownOp for an op id that only a remote-marked record names — tests/oplog/undo_restore_remote.rs::undo_and_restore_pass_over_a_remote_marked_record_of_the_same_ref
- Refuse a protected backward move — tests/oplog/undo_restore.rs::restore_updates_creates_and_deletes_to_the_checkpoint_as_one_repeat_safe_op

## move_old_refs_in

- With no old refs take no lock and write nothing — tests/oplog/rename_refs.rs::move_old_refs_in
- Refuse an old folder left without a new folder before taking a lock — tests/oplog/rename_refs.rs::move_old_refs_in
- Move old refs to their new prefixes atomically as one rename-refs op — tests/oplog/rename_refs.rs::move_old_refs_in
- Settle only open rename-refs intents before the new transaction — tests/oplog/rename_refs.rs::rename_kill_repeat_settles_only_rename_intents
- A mixed rename intent stops the repeat without writing — tests/oplog/rename_refs.rs::rename_kill_repeat_settles_only_rename_intents

## Log::new

- Bind operations to the supplied git and store — tests/log_ops.rs::log_ops::apply_moves_its_refs_and_reads_back_done

## LogOps::apply (Log)

- Move refs and record Done — tests/log_ops.rs::log_ops::apply_moves_its_refs_and_reads_back_done
- Return Repeated for a completed key — tests/log_ops.rs::log_ops::same_key_again_answers_repeated
- Pass over a remote-marked done record with the same key, so the op moves its refs and answers Done — tests/oplog/remote_done_not_repeated.rs::remote_done_not_repeated
- Move no refs when an old value is stale — tests/log_ops.rs::log_ops::stale_old_value_moves_nothing

## LogOps::apply_with_values (Log)

- Record the caller's values with the operation — tests/log_ops.rs::log_ops::values_read_back_with_their_record

## LogOps::apply_protected (Log)

- Refuse a protected rewind without moving the ref — tests/log_ops.rs::log_ops::protected_ref_moved_backward_is_refused

## LogOps::apply_protected_with_values (Log)

- Preserve caller values on a protected fast-forward — tests/oplog/protected_values.rs::protected_values_fast_forward_moves_ref_and_records_values

## LogOps::apply_protected_with_step (Log)

- Run the step after intent and before the transaction — tests/oplog/protected_step.rs::protected_step_runs_between_intent_and_transaction

## LogOps::recover (Log)

- Close local intents according to the actual refs — tests/oplog/recovery.rs::recover_in

## LogOps::with_lock_waiting (Log)

- Run work under a free lock and release it afterward — tests/log_ops.rs::log_ops::free_lock_runs_the_work_and_is_free_after
- Return the live holder without running work at zero wait — tests/log_ops.rs::log_ops::held_lock_answers_its_holder

## LogOps::with_lock_notifying (Log)

- Report the holder once when waiting — tests/oplog/with_lock.rs::notify[Duration::from_millis(61)]

## LogOps::open_intent (Log)

- Return None for an unknown op id — tests/log_ops.rs::log_ops::unknown_op_id_has_no_open_intent

## LogOps::read_op_log (Log)

- Read back the completed record — tests/log_ops.rs::log_ops::apply_moves_its_refs_and_reads_back_done

## LogOps::read_valued_log (Log)

- Read back the values with their record — tests/log_ops.rs::log_ops::values_read_back_with_their_record

## LogOps::new_op_id (Log)

- Return distinct op ids on successive calls — tests/log_ops.rs::log_ops::two_op_ids_and_two_change_ids_differ

## LogOps::new_change_id (Log)

- Return distinct change ids on successive calls — tests/log_ops.rs::log_ops::two_op_ids_and_two_change_ids_differ

## LogOps::unix_now (Log)

- Return whole Unix seconds from the bound clock — tests/log_ops.rs::unix_now_reads_whole_store_seconds

## LogOps::pids (Log)

- Return the bound store's live pid probe — tests/log_ops.rs::pids_tracks_the_bound_store

## LogOps::with_lock (Log)

- Work observes the named lock, and success or a work error releases it — tests/oplog/with_lock.rs::work_observes_the_named_lock_and_success_or_work_error_always_releases_it

## LogOps::open_remote_intent (Log)

- Write one marked intent and move no ref — tests/oplog/remote_intents.rs::open_remote_intent_writes_one_marked_intent_and_moves_no_ref
- A bad ref name is BadMove and writes nothing — tests/oplog/remote_intents.rs::bad_ref_name_is_bad_move_and_writes_nothing

## LogOps::close_intent (Log)

- Done appends Moved, keeping the remote mark and values — tests/oplog/recovery.rs::close_intent_in[IntentClose::Done]

## LogOps::read_marked_log (Log)

- Read each record with its remote mark — tests/oplog/marked_lines.rs::read_marks

## LogOps::host_name (Log)

- Answer the bound store's host name, never empty — tests/log_ops.rs::log_ops::host_name_is_not_empty
