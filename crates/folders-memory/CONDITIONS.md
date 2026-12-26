# folders-memory conditions

Setter and reader names: set_answer, calls.

## FoldersMemory::new

- Start with no calls recorded and no answers set — src/new_tests.rs::new

## FoldersMemory::lock

- Recover access to state after the mutex is poisoned — src/lock_tests.rs::lock

## FoldersMemory::set_answer

- Give a method's answers back in the order set, apart from other methods' answers — src/set_answer_tests.rs::set_answer

## FoldersMemory::calls

- Record every call with its arguments, lock waits and receipts excepted, in call order — src/calls_tests.rs::calls

## FoldersMemory::take

- Panic naming the method when no answer is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method
- Panic naming the method when only another method's answer is left — src/impl_folders_ops_tests.rs::another_methods_answer_does_not_answer

## FoldersOps::attempts_left (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [attempts_left]
- Answer the answer set for attempts_left — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [attempts_left]
- Panic naming attempts_left when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [attempts_left]

## FoldersOps::clone_build_dirs (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [clone_build_dirs]
- Answer the answer set for clone_build_dirs — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [clone_build_dirs]
- Panic naming clone_build_dirs when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [clone_build_dirs]

## FoldersOps::disk (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [disk]
- Answer the answer set for disk — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [disk]
- Panic naming disk when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [disk]

## FoldersOps::drop_attempts_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [drop_attempts_set_aside]
- Answer the answer set for drop_attempts_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [drop_attempts_set_aside]
- Panic naming drop_attempts_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [drop_attempts_set_aside]
- Refuse a bad zone name with a Plan error giving the reason — tests/folders_ops.rs::folders_ops::drop_attempts_refuses_a_bad_zone_name
- Refuse a bad request name with a Plan error — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call [drop_attempts request]
- Keep the set answer and record the call when refusing — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call

## FoldersOps::drop_request_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [drop_request_set_aside]
- Answer the answer set for drop_request_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [drop_request_set_aside]
- Panic naming drop_request_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [drop_request_set_aside]

## FoldersOps::finish_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [finish_set_aside]
- Answer the answer set for finish_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [finish_set_aside]
- Panic naming finish_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [finish_set_aside]

## FoldersOps::folder_presence (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [folder_presence]
- Answer the answer set for folder_presence — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [folder_presence]
- Panic naming folder_presence when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [folder_presence]

## FoldersOps::folder_unsaved (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [folder_unsaved]
- Answer the answer set for folder_unsaved — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [folder_unsaved]
- Panic naming folder_unsaved when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [folder_unsaved]

## FoldersOps::force_remove_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [force_remove_set_aside]
- Answer the answer set for force_remove_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [force_remove_set_aside]
- Panic naming force_remove_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [force_remove_set_aside]

## FoldersOps::keep_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [keep_set_aside]
- Answer the answer set for keep_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [keep_set_aside]
- Panic naming keep_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [keep_set_aside]
- Refuse a bad zone name with a Plan error — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call [keep zone]
- Refuse a bad request name with a Plan error giving the reason — tests/folders_ops.rs::folders_ops::keep_refuses_a_bad_request_name
- Refuse attempt zero with a Plan error giving the reason — tests/folders_ops.rs::folders_ops::keep_refuses_attempt_zero
- Keep the set answer and record the call when refusing — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call

## FoldersOps::make_attempts_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [make_attempts_waiting]
- Answer the answer set for make_attempts_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [make_attempts_waiting]
- Panic naming make_attempts_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [make_attempts_waiting]

## FoldersOps::make_checkout_folder_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [make_checkout_folder_waiting]
- Answer the answer set for make_checkout_folder_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [make_checkout_folder_waiting]
- Panic naming make_checkout_folder_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [make_checkout_folder_waiting]

## FoldersOps::make_request_folder_on_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [make_request_folder_on_waiting]
- Answer the answer set for make_request_folder_on_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [make_request_folder_on_waiting]
- Panic naming make_request_folder_on_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [make_request_folder_on_waiting]

## FoldersOps::make_request_folder_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [make_request_folder_waiting]
- Answer the answer set for make_request_folder_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [make_request_folder_waiting]
- Panic naming make_request_folder_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [make_request_folder_waiting]

## FoldersOps::make_zone_folder_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [make_zone_folder_waiting]
- Answer the answer set for make_zone_folder_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [make_zone_folder_waiting]
- Panic naming make_zone_folder_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [make_zone_folder_waiting]

## FoldersOps::move_folder_with_receipts (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [move_folder_with_receipts]
- Answer the answer set for move_folder_with_receipts — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [move_folder_with_receipts]
- Panic naming move_folder_with_receipts when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [move_folder_with_receipts]

## FoldersOps::narrow_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [narrow_waiting]
- Answer the answer set for narrow_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [narrow_waiting]
- Panic naming narrow_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [narrow_waiting]

## FoldersOps::need_checkout_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [need_checkout_waiting]
- Answer the answer set for need_checkout_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [need_checkout_waiting]
- Panic naming need_checkout_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [need_checkout_waiting]

## FoldersOps::need_records (FoldersMemory)

- Record the call — src/calls_tests.rs::calls [need_records]
- Answer the answer set for need_records — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [need_records]
- Panic naming need_records when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [need_records]

## FoldersOps::need_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [need_waiting]
- Answer the answer set for need_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [need_waiting]
- Panic naming need_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [need_waiting]

## FoldersOps::read_checkout_record (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [read_checkout_record]
- Answer the answer set for read_checkout_record — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [read_checkout_record]
- Panic naming read_checkout_record when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [read_checkout_record]
- Pass the shared contract cases with the runner's queued answers — tests/folders_ops.rs::folder_records::read_checkout_record_answers_the_checkout_record

## FoldersOps::read_folder_record (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [read_folder_record]
- Answer the answer set for read_folder_record — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [read_folder_record]
- Panic naming read_folder_record when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [read_folder_record]

## FoldersOps::read_recorded_base (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [read_recorded_base]
- Answer the answer set for read_recorded_base — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [read_recorded_base]
- Panic naming read_recorded_base when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [read_recorded_base]
- Pass the shared contract cases with the runner's queued answers — tests/folders_ops.rs::folder_records::read_recorded_base_answers_the_folder_record
- The runner's undecodable seed answers the real decoder's reason missing key "request", and the runner queues no answer the suite never takes — tests/folders_ops.rs::folder_records::read_recorded_base_answers_the_folder_record

## FoldersOps::read_zone_merge (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [read_zone_merge]
- Answer the answer set for read_zone_merge — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [read_zone_merge]
- Panic naming read_zone_merge when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [read_zone_merge]

## FoldersOps::remake_orphans (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [remake_orphans]
- Answer the answer set for remake_orphans — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [remake_orphans]
- Panic naming remake_orphans when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [remake_orphans]

## FoldersOps::remove_every_folder (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [remove_every_folder]
- Answer the answer set for remove_every_folder — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [remove_every_folder]
- Panic naming remove_every_folder when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [remove_every_folder]

## FoldersOps::remove_set_aside (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [remove_set_aside]
- Answer the answer set for remove_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [remove_set_aside]
- Panic naming remove_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [remove_set_aside]

## FoldersOps::restart_zone_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [restart_zone_waiting]
- Answer the answer set for restart_zone_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [restart_zone_waiting]
- Panic naming restart_zone_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [restart_zone_waiting]

## FoldersOps::rewrite_checkout_base (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [rewrite_checkout_base]
- Answer the answer set for rewrite_checkout_base — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [rewrite_checkout_base]
- Panic naming rewrite_checkout_base when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [rewrite_checkout_base]
- Pass the shared contract cases with the runner's queued answers; success holds only because the runner queues the suite's new base, since FoldersMemory computes no rewrite — tests/folders_ops.rs::folder_records::rewrite_checkout_base_rewrites_a_checkout_record_only

## FoldersOps::rewrite_request_base (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [rewrite_request_base]
- Answer the answer set for rewrite_request_base — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [rewrite_request_base]
- Panic naming rewrite_request_base when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [rewrite_request_base]
- Pass the shared contract cases with the runner's queued answers; success holds only because the runner queues the suite's new base, since FoldersMemory computes no rewrite — tests/folders_ops.rs::folder_records::rewrite_request_base_rewrites_a_request_record_only
- Pass the shared bad-partner rows with the runner's queued Plan refusal and unchanged base; the refusal holds only because the runner queues it, since FoldersMemory runs no check_partner — tests/folders_ops.rs::folder_records::rewrite_request_base_refuses_a_bad_partner_first

## FoldersOps::set_zone_merge (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [set_zone_merge]
- Answer the answer set for set_zone_merge — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [set_zone_merge]
- Panic naming set_zone_merge when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [set_zone_merge]

## FoldersOps::set_zone_paths_waiting (FoldersMemory)

- Record the call with its arguments, target included — src/calls_tests.rs::calls [set_zone_paths_waiting]
- Answer the answer set for set_zone_paths_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [set_zone_paths_waiting]
- Panic naming set_zone_paths_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [set_zone_paths_waiting]

## FoldersOps::sweep_build (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [sweep_build]
- Answer the answer set for sweep_build — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [sweep_build]
- Panic naming sweep_build when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [sweep_build]

## FoldersOps::sweep_refs (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [sweep_refs]
- Answer the answer set for sweep_refs — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [sweep_refs]
- Panic naming sweep_refs when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [sweep_refs]

## FoldersOps::sweep_set_aside (FoldersMemory)

- Record the call — src/calls_tests.rs::calls [sweep_set_aside]
- Answer the answer set for sweep_set_aside — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [sweep_set_aside]
- Panic naming sweep_set_aside when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [sweep_set_aside]

## FoldersOps::uninit_folder_checks (FoldersMemory)

- Record the call — src/calls_tests.rs::calls [uninit_folder_checks]
- Answer the answer set for uninit_folder_checks — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [uninit_folder_checks]
- Panic naming uninit_folder_checks when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [uninit_folder_checks]

## FoldersOps::widen_waiting (FoldersMemory)

- Record the call with its arguments — src/calls_tests.rs::calls [widen_waiting]
- Answer the answer set for widen_waiting — src/impl_folders_ops_tests.rs::each_method_answers_what_the_test_set_for_it [widen_waiting]
- Panic naming widen_waiting when none is left — src/impl_folders_ops_tests.rs::no_answer_left_panics_naming_the_method [widen_waiting]
- Refuse a path outside the folder with a Plan error giving the reason — tests/folders_ops.rs::folders_ops::widen_refuses_a_path_outside_the_folder
- Refuse an empty path list with a Plan error — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call [widen no paths]
- Keep the set answer and record the call when refusing — src/impl_folders_ops_tests.rs::a_refusal_keeps_the_answer_and_records_the_call
