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

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — wuji-api contract::join_ops::replay_mapped_checks_onto_before_tip
- Answer TipMissing naming the tip ref the git lacks — wuji-api contract::join_ops::replay_mapped_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip ref's commit is the base — wuji-api contract::join_ops::replay_mapped_empty_range_is_clean
- Otherwise answer the next answer set for replay_mapped — src/impl_join_ops_tests.rs::replay_mapped
- Panic naming replay_mapped when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped"]

## JoinOps::replay_mapped_by_id (JoinMemory)

- Answer OntoMissing for an onto the git lacks, before the tip is looked at — wuji-api contract::join_ops::replay_mapped_by_id_checks_onto_before_tip
- Answer TipMissing naming the tip id the git lacks — wuji-api contract::join_ops::replay_mapped_by_id_refuses_a_missing_tip
- Answer Clean(onto) with nothing mapped or settled when the tip is the base — wuji-api contract::join_ops::replay_mapped_by_id_empty_range_is_clean
- Otherwise answer the next answer set for replay_mapped_by_id — src/impl_join_ops_tests.rs::replay_mapped_by_id
- Panic naming replay_mapped_by_id when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped_by_id"]

## JoinOps::replay_mapped_continued (JoinMemory)

- Answer OntoMissing for an onto the git lacks, keeping the answer set — src/impl_join_ops_tests.rs::replay_mapped_continued
- Otherwise answer the next answer set for replay_mapped_continued — src/impl_join_ops_tests.rs::replay_mapped_continued
- Panic naming replay_mapped_continued when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_mapped_continued"]

## JoinOps::resolved_commit_of (JoinMemory)

- Answer the next answer set for resolved_commit_of — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming resolved_commit_of when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["resolved_commit_of"]

## JoinOps::replay_range_start_with_origin (JoinMemory)

- Answer the next answer set for replay_range_start_with_origin — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming replay_range_start_with_origin when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["replay_range_start_with_origin"]

## JoinOps::settle_receipts (JoinMemory)

- Answer a Clean outcome as given with nothing settled — wuji-api contract::join_ops::clean_receipts_are_unchanged
- Answer a Clean outcome's own id, not onto's, without an answer set — src/impl_join_ops_tests.rs::settle_receipts
- Answer a Conflicted outcome with the next answer set for settle_receipts — src/impl_join_ops_tests.rs::settle_receipts
- Panic naming settle_receipts when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["settle_receipts"]

## JoinOps::read_marked_files (JoinMemory)

- Answer the next answer set for read_marked_files — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming read_marked_files when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["read_marked_files"]

## JoinOps::write_conflicted_files (JoinMemory)

- Answer the next answer set for write_conflicted_files — src/impl_join_ops_tests.rs::answered_only_from_what_the_test_set
- Panic naming write_conflicted_files when none is left — src/impl_join_ops_tests.rs::no_answer_left_panics_naming_the_method["write_conflicted_files"]
