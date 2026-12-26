# join-memory conditions

Setter and reader names: set_answer, calls.

## JoinMemory::new

- Start with no calls recorded and no answers set — src/join_memory_new_tests.rs::new

## JoinMemory::lock

- Recover access to state after the mutex is poisoned — src/join_memory_lock_tests.rs::lock

## JoinMemory::set_answer

- Give a method's answers back in the order set, apart from other methods' answers — src/join_memory_set_answer_tests.rs::set_answer

## JoinMemory::calls

- Record every call with its arguments, receipts excepted, in call order, including calls that fail their checks — src/join_memory_calls_tests.rs::calls

## JoinMemory::take

- Panic naming the method when no answer is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method
- Panic naming the method when only another method's answer is left — src/impl_join_ops_tests.rs::another_methods_answer_does_not_answer

## JoinOps::replay_mapped (JoinMemory)

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — crates/wuji-api/src/contract/join_ops/replay_mapped_checks_onto_before_tip.rs::replay_mapped_checks_onto_before_tip
- Answer TipMissing naming the tip ref the git lacks — crates/wuji-api/src/contract/join_ops/replay_mapped_refuses_a_missing_tip.rs::replay_mapped_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip ref's commit is the base — crates/wuji-api/src/contract/join_ops/replay_mapped_empty_range_is_clean.rs::replay_mapped_empty_range_is_clean
- Otherwise answer the next answer set for replay_mapped — src/impl_join_ops_tests.rs::replay_mapped
- Panic naming replay_mapped when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped"]

## JoinOps::replay_mapped_by_id (JoinMemory)

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_checks_onto_before_tip.rs::replay_mapped_by_id_checks_onto_before_tip
- Answer TipMissing naming the tip id the git lacks — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_refuses_a_missing_tip.rs::replay_mapped_by_id_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip is the base — crates/wuji-api/src/contract/join_ops/replay_mapped_by_id_empty_range_is_clean.rs::replay_mapped_by_id_empty_range_is_clean
- Otherwise answer the next answer set for replay_mapped_by_id — src/impl_join_ops_tests.rs::replay_mapped_by_id
- Panic naming replay_mapped_by_id when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped_by_id"]

## JoinOps::replay_mapped_continued (JoinMemory)

- Answer OntoMissing for an onto the git lacks, keeping the answer set — src/impl_join_ops_tests.rs::replay_mapped_continued
- Otherwise answer the next answer set for replay_mapped_continued — src/impl_join_ops_tests.rs::replay_mapped_continued
- Panic naming replay_mapped_continued when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped_continued"]

## JoinOps::resolved_commit_of (JoinMemory)

- Answer the next answer set for resolved_commit_of — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming resolved_commit_of when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["resolved_commit_of"]

## JoinOps::continue_line (JoinMemory)

- Record the call with its commit, remaining and tip, and answer the next answer set for continue_line — src/impl_join_ops_tests.rs::continue_line
- Panic naming continue_line when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["continue_line"]

## JoinOps::replay_range_start_with_origin (JoinMemory)

- Answer the next answer set for replay_range_start_with_origin — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming replay_range_start_with_origin when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_range_start_with_origin"]

## JoinOps::settle_receipts (JoinMemory)

- Answer a Clean outcome as given with nothing settled — crates/wuji-api/src/contract/join_ops/clean_receipts_are_unchanged.rs::clean_receipts_are_unchanged
- Answer a Clean outcome's own id, not onto's, without an answer set — src/impl_join_ops_tests.rs::settle_receipts
- Answer a Conflicted outcome with the next answer set for settle_receipts — src/impl_join_ops_tests.rs::settle_receipts
- Panic naming settle_receipts when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["settle_receipts"]

## JoinOps::read_marked_files (JoinMemory)

- Answer the next answer set for read_marked_files — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming read_marked_files when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["read_marked_files"]

## JoinOps::write_conflicted_files (JoinMemory)

- Answer the next answer set for write_conflicted_files — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming write_conflicted_files when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["write_conflicted_files"]

## JoinOps::absorb (JoinMemory)

- Record the call and answer the next answer set for absorb — src/impl_join_ops_tests.rs::absorb

## JoinOps::absorb_checkout (JoinMemory)

- Record the call and answer the next answer set for absorb_checkout — src/impl_join_ops_tests.rs::absorb_checkout

## JoinOps::check_restore_join_state (JoinMemory)

- Record the call and answer the next answer set for check_restore_join_state — src/impl_join_ops_tests.rs::check_restore_join_state

## JoinOps::join_on_base_with_origin (JoinMemory)

- Record the call, receipts excepted, and answer the next answer set for join_on_base_with_origin — src/impl_join_ops_tests.rs::join_on_base_with_origin["partners-conflicted"]
- Record the call and return the NothingToJoin answer with its base — src/impl_join_ops_tests.rs::join_on_base_with_origin["nothing-to-join"]

## JoinOps::join_checkout (JoinMemory)

- Record the call, receipts excepted, and answer the next answer set for join_checkout — src/impl_join_ops_tests.rs::join_checkout["rebased"]
- Record the call and return the NothingToJoin answer with its base — src/impl_join_ops_tests.rs::join_checkout["nothing-to-join"]
- Panic naming join_checkout when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["join_checkout"]

## JoinOps::make_partner_merge (JoinMemory)

- Record the call, receipts excepted, and answer the next answer set for make_partner_merge, with or without partners — src/impl_join_ops_tests.rs::make_partner_merge

## JoinOps::overlap (JoinMemory)

- Record the call and answer the next answer set for overlap, not one set for overlap_for — src/impl_join_ops_tests.rs::overlap

## JoinOps::overlap_for (JoinMemory)

- Record the call and answer the next answer set for overlap_for, not one set for overlap — src/impl_join_ops_tests.rs::overlap_for

## JoinOps::cut_partner_side (JoinMemory)

- Record the call with the pin as given, an oid or not, and answer the next answer set for cut_partner_side — src/impl_join_ops_tests.rs::cut_partner_side

## JoinOps::partner_side (JoinMemory)

- Record the call and answer the next answer set for partner_side — src/impl_join_ops_tests.rs::partner_side

## JoinOps::paused_join (JoinMemory)

- Record the call and answer the next answer set for paused_join — src/impl_join_ops_tests.rs::paused_join

## JoinOps::put_back_resolutions (JoinMemory)

- Record the call and answer the next answer set for put_back_resolutions — src/impl_join_ops_tests.rs::put_back_resolutions

## JoinOps::release_partners (JoinMemory)

- Record the call, receipts excepted, and answer the next answer set for release_partners — src/impl_join_ops_tests.rs::release_partners

## JoinOps::resolve_on_base (JoinMemory)

- Record the call, receipts excepted, and answer the next answer set for resolve_on_base — src/impl_join_ops_tests.rs::resolve_on_base

## JoinOps::restore_join_state (JoinMemory)

- Record the call and answer the next answer set for restore_join_state — src/impl_join_ops_tests.rs::restore_join_state
