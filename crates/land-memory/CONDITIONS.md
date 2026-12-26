# land-memory conditions

Setter and reader names: set_answer, calls.

## LandMemory::new

- Start with no calls recorded and no answers set — src/land_memory_new_tests.rs::new

## LandMemory::lock

- Recover access to state after the mutex is poisoned — src/land_memory_lock_tests.rs::lock

## LandMemory::set_answer

- Give a method's answers back in the order set, apart from other methods' answers — src/land_memory_set_answer_tests.rs::set_answer

## LandMemory::calls

- Record every call with its arguments, receipts excepted, in call order, including a call that is refused — src/land_memory_calls_tests.rs::calls

## LandMemory::take

- Panic naming the method when no answer is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method
- Panic naming the method when only another method's answer is left — src/impl_land_ops_tests.rs::another_methods_answer_does_not_answer

## LandOps::read_squash (LandMemory)

- Answer the next answer set for read_squash — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_squash when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_squash]

## LandOps::squash_with_commit_hooks (LandMemory)

- Answer the next answer set for squash_with_commit_hooks — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming squash_with_commit_hooks when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [squash_with_commit_hooks]

## LandOps::squash_part_with_commit_hooks (LandMemory)

- Answer the next answer set for squash_part_with_commit_hooks — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming squash_part_with_commit_hooks when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [squash_part_with_commit_hooks]

## LandOps::squash_request_with_commit_hooks (LandMemory)

- Answer the next answer set for squash_request_with_commit_hooks — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming squash_request_with_commit_hooks when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [squash_request_with_commit_hooks]

## LandOps::would_merge (LandMemory)

- Answer the next answer set for would_merge — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming would_merge when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [would_merge]

## LandOps::would_merge_with (LandMemory)

- Answer the next answer set for would_merge_with — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming would_merge_with when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [would_merge_with]

## LandOps::land_batch_checked (LandMemory)

- Answer the next answer set for land_batch_checked — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming land_batch_checked when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [land_batch_checked]

## LandOps::land_batch_checked_with_resolution (LandMemory)

- Answer the next answer set for land_batch_checked_with_resolution — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming land_batch_checked_with_resolution when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [land_batch_checked_with_resolution]

## LandOps::back_out_batch (LandMemory)

- Answer the next answer set for back_out_batch — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming back_out_batch when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [back_out_batch]

## LandOps::commit_files_with_commit_hooks (LandMemory)

- Answer the next answer set for commit_files_with_commit_hooks — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming commit_files_with_commit_hooks when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [commit_files_with_commit_hooks]

## LandOps::read_landing_batch (LandMemory)

- Answer the next answer set for read_landing_batch — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_landing_batch when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_landing_batch]

## LandOps::read_landing_requests (LandMemory)

- Answer the next answer set for read_landing_requests — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_landing_requests when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_landing_requests]

## LandOps::read_landing_resolutions (LandMemory)

- Answer the next answer set for read_landing_resolutions — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_landing_resolutions when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_landing_resolutions]

## LandOps::publish_with_push_judged_recorded (LandMemory)

- Answer the next answer set for publish_with_push_judged_recorded — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming publish_with_push_judged_recorded when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [publish_with_push_judged_recorded]

## LandOps::publish_hotfix_recorded (LandMemory)

- Answer the next answer set for publish_hotfix_recorded — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming publish_hotfix_recorded when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [publish_hotfix_recorded]

## LandOps::after_publish_pausing (LandMemory)

- Answer the next answer set for after_publish_pausing — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming after_publish_pausing when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [after_publish_pausing]

## LandOps::after_hotfix_pausing (LandMemory)

- Answer the next answer set for after_hotfix_pausing — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming after_hotfix_pausing when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [after_hotfix_pausing]

## LandOps::pause_zone_replay (LandMemory)

- Answer the next answer set for pause_zone_replay — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming pause_zone_replay when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [pause_zone_replay]

## LandOps::resolve_zone_replay (LandMemory)

- Answer the next answer set for resolve_zone_replay — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming resolve_zone_replay when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [resolve_zone_replay]

## LandOps::published_zone_squash (LandMemory)

- Answer the next answer set for published_zone_squash — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming published_zone_squash when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [published_zone_squash]

## LandOps::check_hooks_path (LandMemory)

- Answer the next answer set for check_hooks_path — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming check_hooks_path when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [check_hooks_path]

## LandOps::check_chain (LandMemory)

- Answer the next answer set for check_chain — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming check_chain when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [check_chain]

## LandOps::read_guard_file (LandMemory)

- Answer the next answer set for read_guard_file — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_guard_file when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_guard_file]

## LandOps::read_guard_chain (LandMemory)

- Answer the next answer set for read_guard_chain — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_guard_chain when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_guard_chain]

## LandOps::guard_status (LandMemory)

- Answer the next answer set for guard_status — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming guard_status when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [guard_status]

## LandOps::guard_chain_status (LandMemory)

- Answer the next answer set for guard_chain_status — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming guard_chain_status when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [guard_chain_status]

## LandOps::guard_install_chained (LandMemory)

- Answer the next answer set for guard_install_chained — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming guard_install_chained when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [guard_install_chained]

## LandOps::guard_uninstall (LandMemory)

- Answer the next answer set for guard_uninstall — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming guard_uninstall when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [guard_uninstall]

## LandOps::read_guard_packs (LandMemory)

- Answer the next answer set for read_guard_packs — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming read_guard_packs when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [read_guard_packs]

## LandOps::rewrite_old_guard_hooks (LandMemory)

- Answer the next answer set for rewrite_old_guard_hooks — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming rewrite_old_guard_hooks when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [rewrite_old_guard_hooks]

## LandOps::record_evidence (LandMemory)

- Answer BadName naming the name is_evidence_name refuses — wuji-api contract::land_ops::record_evidence_refuses_a_bad_name
- Answer BadName before the detail is looked at — wuji-api contract::land_ops::record_evidence_checks_the_name_before_the_detail
- Answer BadDetail naming a detail is_evidence_detail refuses, after the name check — wuji-api contract::land_ops::record_evidence_refuses_a_bad_detail
- Keep the answer set when the detail is refused — src/impl_land_ops_tests.rs::record_evidence_with_a_bad_detail_keeps_the_set_answer
- Keep the answer set when the name is refused — src/impl_land_ops_tests.rs::record_evidence_with_a_bad_name_keeps_the_set_answer
- Otherwise answer the next answer set for record_evidence — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming record_evidence when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [record_evidence]

## LandOps::evidence_for (LandMemory)

- Answer the next answer set for evidence_for — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming evidence_for when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [evidence_for]

## LandOps::missing_evidence (LandMemory)

- Answer the next answer set for missing_evidence — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming missing_evidence when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [missing_evidence]

## LandOps::bisect (LandMemory)

- Answer the next answer set for bisect — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming bisect when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [bisect]

## LandOps::culprit_resolution (LandMemory)

- Answer the next answer set for culprit_resolution — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming culprit_resolution when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [culprit_resolution]

## LandOps::backup (LandMemory)

- Answer the next answer set for backup — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming backup when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [backup]

## LandOps::restore_backup (LandMemory)

- Answer BadHost naming a host check_backup_host refuses — wuji-api contract::land_ops::restore_backup_refuses_a_bad_host
- Record the call and keep the answer set when the host is refused — src/impl_land_ops_tests.rs::restore_backup_with_a_bad_host_keeps_the_set_answer
- Otherwise answer the next answer set for restore_backup — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming restore_backup when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [restore_backup]

## LandOps::push_branch (LandMemory)

- Answer the next answer set for push_branch — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming push_branch when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [push_branch]

## LandOps::promote (LandMemory)

- Answer NotProtected naming a branch check_protected_branch refuses — wuji-api contract::land_ops::promote_refuses_an_unprotected_branch
- Record the call and keep the answer set when the branch is refused — src/impl_land_ops_tests.rs::promote_with_an_unprotected_branch_keeps_the_set_answer
- Otherwise answer the next answer set for promote — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming promote when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [promote]

## LandOps::answer_rereview (LandMemory)

- Answer the next answer set for answer_rereview — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming answer_rereview when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [answer_rereview]

## LandOps::withdraw (LandMemory)

- Answer the next answer set for withdraw — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming withdraw when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [withdraw]

## LandOps::withdraw_request (LandMemory)

- Answer the next answer set for withdraw_request — src/impl_land_ops_tests.rs::answered_from_what_the_test_set
- Panic naming withdraw_request when none is left — src/impl_land_ops_tests.rs::no_answer_left_panics_naming_the_method [withdraw_request]
