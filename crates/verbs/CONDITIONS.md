# verbs

## with_settled

- Put the settled line before a folder-gone line and keep the settled JSON field — src/report/with_settled_tests.rs::with_settled_adds_the_field_and_the_line

## read_base_of

- Return the checkout record's base with no partners, or the folder's recorded base with its partners — src/request_base/read_base_of_tests.rs::read_base_of_answers_gone_only_when_the_folder_does_not_stand[checkout found,folder found]
- A failed checkout base read answers Gone only when the folder is absent; when it stands, preserve the joined folder error or the missing checkout record message — src/request_base/read_base_of_tests.rs::read_base_of_answers_gone_only_when_the_folder_does_not_stand[checkout error absent,checkout error present,checkout missing absent,checkout missing present]

## read_request_base

- Return the recorded base when found; for a missing or failed record read answer Gone when the folder is absent, otherwise retain the failure — src/request_base/read_request_base_tests.rs::read_request_base_distinguishes_missing_folder_from_record_failure[found,missing absent,missing present,error absent,error present]

## FolderRecordsStandIn

- FolderRecordsStandIn answers the FolderRecords contract — src/request_base/folder_records_stand_in/impl_folder_records_tests.rs::folder_records::read_checkout_record_answers_the_checkout_record, src/request_base/folder_records_stand_in/impl_folder_records_tests.rs::folder_records::read_recorded_base_answers_the_folder_record, src/request_base/folder_records_stand_in/impl_folder_records_tests.rs::folder_records::rewrite_checkout_base_rewrites_a_checkout_record_only, src/request_base/folder_records_stand_in/impl_folder_records_tests.rs::folder_records::rewrite_request_base_rewrites_a_request_record_only; an unreadable record that read_checkout_record (text naming a checkout) or read_recorded_base (text naming none) reads through git_dir is a Record error naming <git_dir>/wuji-folder.json and the decoder's reason, as folders' record_path gives it — src/request_base/read_base_of_tests.rs::read_base_of_answers_gone_only_when_the_folder_does_not_stand[checkout error present], src/request_base/read_request_base_tests.rs::read_request_base_distinguishes_missing_folder_from_record_failure[error present]
- FolderRecordsStandIn's rewrite_checkout_base and rewrite_request_base of an unreadable record answer a Record error naming the stand-in's git_dir joined with wuji-folder.json, not the folder, and leave the record as it was — src/request_base/folder_records_stand_in/rewrite_checkout_base_tests.rs::rewrite_checkout_base_names_the_record_file_of_an_unreadable_record, src/request_base/folder_records_stand_in/rewrite_request_base_tests.rs::rewrite_request_base_names_the_record_file_of_an_unreadable_record
- FolderRecordsStandIn reads an unreadable record as folders does: read_checkout_record answers nothing when the record text names no checkout and a Record error when it names one; read_recorded_base answers nothing when it names a checkout and a Record error when it names none — src/request_base/folder_records_stand_in/read_checkout_record_tests.rs::read_checkout_record_answers_an_unreadable_record_as_folders[names a checkout,names no checkout], src/request_base/folder_records_stand_in/read_recorded_base_tests.rs::read_recorded_base_answers_an_unreadable_record_as_folders[names a checkout,names no checkout]
- FolderRecordsStandIn's rewrite_request_base refuses a partner whose zone or request name the branch rules refuse with a plan error, before it reads or rewrites the record — src/request_base/folder_records_stand_in/rewrite_request_base_tests.rs::rewrite_request_base_refuses_a_bad_partner[bad zone,bad request,bad zone before a git failure]

## base_read_report

- Report a gone folder or the read failure, retaining earlier lines first — src/request_base/base_read_report_tests.rs::base_read_report_preserves_earlier_lines_and_distinguishes_gone[gone,gone after move,failed,failed after move]

## gone_or_failed

- Answer Gone for an absent folder — src/request_base/gone_or_failed_tests.rs::gone_or_failed_distinguishes_absence_from_a_failed_entry[absent]
- Preserve the supplied failure when the folder stands or entry fails — src/request_base/gone_or_failed_tests.rs::gone_or_failed_distinguishes_absence_from_a_failed_entry[present,entry error]

## skip_gone_folder

- A listed folder whose read fails is skipped only when its presence is Gone or it holds no folder record; present, unreachable or any other presence error stays the read's error — src/folder_records/skip_gone_folder_tests.rs::skip_gone_folder_skips_a_gone_or_record_less_folder

## locked_act_waiting

- Return the failed intent closed by recovery beside the successful act answer — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[open intent, act succeeds]
- Return the failed intent closed by recovery beside the act's refusal — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[open intent, act refuses]
- Return an empty recovered record list when there is no open intent — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[no open intent]
- On a stopped recovery, answer the oplog refusal without running the act and return the intents recovery closed — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[recovery stops after closing]

## recover_into

- Set the recovered list to the intents recovery closed and answer Ok, whether or not an intent was open — src/lock/recover_into_tests.rs::the_closed_records_are_kept_whether_recovery_ends_or_stops[open intent, no open intent]
- On a stopped recovery, answer the oplog refusal under the verb given and still set the recovered list to the intents it closed — src/lock/recover_into_tests.rs::the_closed_records_are_kept_whether_recovery_ends_or_stops[recovery stops after closing]

## locked_two_act_waiting

- Hold one lock when the second is none or equal to the first, and both when they differ — src/lock/locked_two_act_waiting_tests.rs::one_or_two_locks_are_held_for_the_act
- Take the lower key first when the keys are given reversed — src/lock/locked_two_act_waiting_tests.rs::reversed_keys_take_the_lower_key_first
- Refuse as busy without running the act when the second lock is held — src/lock/locked_two_act_waiting_tests.rs::a_held_second_lock_refuses_without_running_the_act

## locked_zone

- Return the failed intent closed by recovery beside the successful act answer — src/lock/locked_zone_tests.rs::the_records_recover_closed_come_back_beside_the_zone_answer[open intent, act succeeds]
- Return an empty recovered record list when there is no open intent — src/lock/locked_zone_tests.rs::the_records_recover_closed_come_back_beside_the_zone_answer[no open intent]
- On a stopped recovery, answer the oplog refusal without running the act and return the intents recovery closed — src/lock/locked_zone_tests.rs::the_records_recover_closed_come_back_beside_the_zone_answer[recovery stops after closing]

## add_merge_pairs

- Leave the JSON map unchanged when there is no TOML input — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[1]
- Leave the JSON map unchanged when the TOML pair list is empty — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[2]
- Add valid TOML pairs, including nested paths, to the JSON map — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[3]
- Propagate the TOML read or parse error unchanged — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[4]
- Refuse a file path that traverses up a directory — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[5]
- Refuse a drive-prefixed file path — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[6]
- Refuse a whitespace-only table name — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[7]
- Refuse a TOML file key already present in the JSON map — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[8]
- Refuse a duplicate file key within the TOML pairs — src/config/add_merge_pairs_tests.rs::add_merge_pairs_extends_the_json_map_or_refuses[9]

## bare_word

- Reject an empty word — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[1]
- Accept a word of ASCII letters and digits — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[2]
- Accept a hyphen — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[3]
- Accept an underscore — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[4]
- Accept a period — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[5]
- Accept a slash — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[6]
- Accept a comma — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[7]
- Accept a colon — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[8]
- Accept an at sign — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[9]
- Accept an equals sign — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[10]
- Accept a plus sign — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[11]
- Accept a percent sign — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[12]
- Reject a word containing a space — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[13]
- Reject a word containing an apostrophe — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[14]
- Reject a word containing a backslash — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[15]
- Reject a word containing non-ASCII text — src/report/bare_word_tests.rs::bare_word_accepts_only_nonempty_safe_ascii[16]

## fill_next_words

- Return text with no marks unchanged — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[1]
- Fill one marked word in place, keeping the text around it — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[2]
- Fill each of two marked words on its own — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[3]
- Fill an empty marked word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[4]
- Drop a stray close and a stray escape around a well-formed marked word, which is still filled — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[5]
- Drop an open with no close, and the stray escape in the text after it — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[6]
- Keep an escaped close as a character of the word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[7]
- Drop the open and the escape when the input ends on an escape inside an unclosed word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[8]
- Keep an escaped escape and an escaped open as characters of the word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[9]
- Drop an open with no close and keep the text after it as plain text — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[10]
- Drop a stray close outside a marked word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[11]
- Drop a stray escape outside a marked word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[12]
- Drop an open whose word meets an unescaped open, keep the text up to it as plain text, and start the word at the later open — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[13]
- Drop an open with no close before a later open, keep the text between as plain text, and fill the later marked word — src/report/fill_next_words_tests.rs::fill_next_words_fills_each_marked_word[14]
- Give back each word next_word marked, with any marks inside it — src/report/fill_next_words_tests.rs::fill_next_words_gives_back_each_word_next_word_marked

## dash_led

- Answer true only for a word whose first character is a dash; an empty word or a dash later in the word is not dash-led — src/args/dash_led_tests.rs::only_a_word_starting_with_a_dash_is_dash_led

## decode_config

- Keep any JSON value at evidence, including null, a negative number and a fraction, and refuse unknown top-level keys — src/config/decode_config_tests.rs::evidence_accepts_every_json_kind_but_not_unknown_config_keys
- A number other than a u64 in a number or string key is refused by that key; a leading zero is a parse refusal — src/config/decode_config_numbers_tests.rs::numbers_out_of_the_subset_are_refused_by_their_key
- The largest u64 is a number — src/config/decode_config_numbers_tests.rs::the_largest_u64_is_a_number
- A boolean is refused by the key that holds it — src/config/decode_config_numbers_tests.rs::a_boolean_is_refused_by_the_key_that_holds_it
- Decode an absent or present checkpoint remote and refuse a non-string, empty or dash-led one — src/config/decode_config_tests.rs::checkpoint_remote_is_optional_and_must_be_a_string
- Decode a config without origin_branch, integration_branch or remote, each absent one as None — src/config/decode_config_tests.rs::origin_integration_and_remote_are_optional

## encode_config

- Preserve nested evidence values, duplicate object keys and escaped strings on rewrite — src/config/encode_config_tests.rs::evidence_round_trips_without_interpreting_its_contents
- Write present evidence after formatter and before save_refuse — src/config/encode_config_tests.rs::evidence_and_save_refuse_follow_the_formatter
- Encode a set checkpoint remote after join_wait_seconds and omit an unset one — src/config/encode_config_tests.rs::checkpoint_remote_is_written_only_when_set_after_join_wait
- Omit each of origin_branch, integration_branch and remote that is not set — src/config/encode_config_tests.rs::origin_integration_and_remote_are_written_only_when_set

## take_name_optional

- Answer None for an absent key — src/config/take_name_optional_tests.rs::an_optional_name_is_absent_taken_or_refused[absent]
- Take a present string — src/config/take_name_optional_tests.rs::an_optional_name_is_absent_taken_or_refused[present]
- Refuse an empty string — src/config/take_name_optional_tests.rs::an_optional_name_is_absent_taken_or_refused[empty]
- Refuse a value that is not a string — src/config/take_name_optional_tests.rs::an_optional_name_is_absent_taken_or_refused[null, number]

## require_origin_branch

- Answer the value when it is set, else refuse as bad-config naming origin_branch with init --origin as next — src/config/config_require_origin_branch_tests.rs::require_origin_branch_gives_the_value_or_refuses_naming_the_key

## require_integration_branch

- Answer the value when it is set, else refuse as bad-config naming integration_branch with init --integration as next — src/config/config_require_integration_branch_tests.rs::require_integration_branch_gives_the_value_or_refuses_naming_the_key

## require_remote

- Answer the value when it is set, else refuse as bad-config naming remote with init --remote as next — src/config/config_require_remote_tests.rs::require_remote_gives_the_value_or_refuses_naming_the_key

## key_not_set_report

- Report a key that is not set as usage, bad-config, with its init flag and --replace as next — src/config/key_not_set_report_tests.rs::a_key_not_set_is_bad_config_with_its_init_flag_as_next

## default_config

- Name no origin, integration or remote and hold init's default build folder, size cap and floor — src/config/default_config_tests.rs::the_default_config_names_no_branch_and_holds_the_init_defaults

## load_config

- With no config file, answer the defaults given with the merge pairs added — src/config/load_config_tests.rs::load_config_takes_the_defaults_only_without_a_config_file[no file]
- With a config file, answer the file's config and leave the defaults unused — src/config/load_config_tests.rs::load_config_takes_the_defaults_only_without_a_config_file[file]

## toml_refusal_text

- Give the toml path, a colon and a space, then the reason — src/config/toml_refusal_text_tests.rs::the_text_is_the_path_then_the_reason

## protected_refs

- List the origin branch before the guard branches when it is set, and only the guard branches when it is absent — src/config/protected_refs_tests.rs::origin_when_set_precedes_guard_branches_in_file_order

## actor_for

- An agent verb in a checkout acts as the branch without refs/heads/, and refuses --actor as usage — src/context/actor_for_tests.rs::an_agent_verb_in_a_checkout_acts_as_its_branch_and_takes_no_actor
- An agent verb in a zone folder is refused, owner the zone's coordinator — src/context/actor_for_tests.rs::an_agent_verb_outside_a_request_folder_is_refused_naming_the_folder

## context_report

- A worktree with no Wuji record is refused not-a-folder, owner whoever makes Wuji folders in this repository — src/context/context_report_tests.rs::a_worktree_without_a_record_is_not_a_wuji_folder_and_asks_for_a_new_one
- Outside any git repository an agent verb is a usage error, not-a-repository, with git's text as its only line, owner whoever ran this command, next run it inside a Wuji folder — src/context/context_report_tests.rs::outside_a_repository_is_a_usage_error_not_a_repository
- A folder record Wuji did not write is refused naming the file, owner whoever makes Wuji folders in this repository, next ask them to make it again — src/context/context_report_tests.rs::a_record_wuji_did_not_write_is_refused_naming_the_file

## repository_report

- Outside any git repository a repository verb keeps the directory line, owner whoever sets up Wuji in this repository, next run ccwuji <verb> inside the git repository — src/context/repository_report_tests.rs::init_outside_a_repository_is_a_usage_error_naming_the_directory

## branch_short_name

- Drop one leading refs/heads/ and nothing else — src/context/branch_short_name_tests.rs::a_checkout_branch_is_named_without_its_heads_prefix_only

## own_usage_report

- Drop the list of every verb and join's --with form — src/args/own_usage_report_tests.rs::a_checkout_usage_answer_names_its_own_verb_only

## folder_record_of

- Answer the record of a zone, request or attempt folder — src/context/folder_record_of_tests.rs::a_folder_answers_its_record_and_a_checkout_is_refused_naming_its_path[zone, request, attempt]
- Refuse a checkout as CheckoutFolder naming the folder's top — src/context/folder_record_of_tests.rs::a_folder_answers_its_record_and_a_checkout_is_refused_naming_its_path[checkout]

## folder_error_why

- Word NotOnParent as `branch <branch> of <path> is not contained in <parent>, and its changes are not on it`, with short branch names — src/folder/folder_error_why_tests.rs::not_joined
- Word PartlyRemoved as the lines of partly_removed_report — src/folder/folder_error_why_tests.rs::folder_unreachable_and_step_refused

## partly_removed_report

- Report a partly removed folder as failed under the verb given, with the error's text then where its work is as lines, owner whoever holds files in the folder open or may delete them, next copy out what is needed, delete it by hand and run ccwuji sweep — src/folder/partly_removed_report_tests.rs::partly_removed_report_words_each_verb_and_path
- With nothing listed as left, word the first line `<path> was partly removed: git removed its worktree entry, and what it left there could not be listed`, the rest unchanged — src/folder/partly_removed_report_tests.rs::partly_removed_report_words_each_verb_and_path

## folder_refusal

- A branch not on its parent is refused with next `repeat once the checkout has joined its parent`, naming no zone — src/folder/folder_refusal_tests.rs::not_on_parent
- `folder_refusal` answers `PartlyRemoved` with failure for any folder: copy out needed files, delete the folder by hand and run `ccwuji sweep` — src/folder/folder_refusal_tests.rs::step_refused_is_a_failure

## folder_error_owner

- A refusal's owner names the checkout, worded when the report is built — src/folder/folder_error_owner_tests.rs::a_refusal_names_its_owner
- `folder_error_owner` names whoever holds files in the partly removed folder open or may delete them — src/folder/folder_error_owner_tests.rs::a_refusal_names_its_owner

## folder_error_report

- `folder_error_report` names the files left behind, warns which work is in no commit and gives the owner and cleanup steps — src/folder/folder_error_report_tests.rs::a_failure_keeps_folder_refusals_next

## folder_refusal_outcome

- `folder_refusal_outcome` answers `PartlyRemoved` with outcome `failed` — src/folder/folder_refusal_outcome_tests.rs::only_a_folder_removed_meanwhile_is_folder_gone
- FolderError::RemovedMeanwhile answers exit 3, outcome `folder-gone` — src/folder/folder_refusal_outcome_tests.rs::only_a_folder_removed_meanwhile_is_folder_gone, src/folder/folder_refusal_outcome_tests.rs::a_folder_removed_meanwhile_is_folder_gone

## folder_error_fields

- folder_error_fields returns the folder path for RemovedMeanwhile and no field for other errors — src/folder/folder_error_fields_tests.rs::folder_error_fields_names_only_a_removed_folder

## lock_name_for

- Answer the join lock named after the branch's lock key for a verb that locks a branch: feature/x locks join-feature_x — src/lock/lock_name_for_tests.rs::branch_takes_the_join_lock_named_after_the_branch

## PUSH_SPEC

- List push after publish-hotfix and before rereview — src/args/verbs_tests.rs::built_verbs_are_listed_alphabetically
- Make push a harness verb under the branch lock that needs the config — src/args/verbs_tests.rs::push_is_a_harness_verb_under_the_branch_lock_that_needs_the_config

## context_report

- Answer a GitError that is the no-folder refusal as refused, folder-gone, naming the folder — src/report/folder_gone_report_tests.rs::context_report_names_a_missing_folder

## folder_gone_report

- Refuse as folder-gone with the line, owner, next and `folder` field naming the folder; earlier lines come first and the line then ends `nothing else changed`, otherwise `nothing changed` — src/report/folder_gone_report_tests.rs::folder_gone_report_names_the_folder_and_prior_moves

## git_folder_gone

- Answer folder-gone only for a no-folder error naming the verb's own folder; another folder's, or any other git error, answers nothing; earlier lines come first and the line then ends `nothing else changed` — src/report/git_folder_gone_tests.rs::only_a_no_folder_answer_for_the_own_folder_is_folder_gone

## own_git_folder_gone

- Answer folder-gone only when both an own folder and a git error are given and the error is the no-folder refusal naming that folder; no own folder, no git error, another git error or another folder's answers nothing; earlier lines come first and the line then ends `nothing else changed` — src/report/own_git_folder_gone_tests.rs::own_git_folder_gone_answers_only_the_own_folder_missing

## own_git_failure

- Answer folder-gone only for a no-folder error naming the own folder given; with no own folder, another folder's, or any other git error, answer the failure with the words given — src/report/own_git_failure_tests.rs::own_git_failure_names_only_its_own_missing_folder

## index_not_set_lines

- Name the commit the branch stands at for an index-not-set error; any other snapshot error gives no line — src/report/index_not_set_lines_tests.rs::index_not_set_lines_say_where_the_branch_stands

## snapshot_git_error

- Answer the git error inside a git, trailers or index-not-set snapshot error; any other snapshot error answers nothing — src/report/snapshot_git_error_tests.rs::snapshot_git_error_finds_git_errors_in_snapshot_shapes

## snapshot_step_failure

- Answer the own folder missing, met by git, the trailers read or the index step, as folder-gone, with the earlier move first and `nothing else changed` after it; an index-not-set error names the commit the branch stands at before it; another folder missing stays the step failure — src/report/git_folder_gone_tests.rs::snapshot_step_failure_distinguishes_folder_and_earlier_move

## snapshot_failure

- Answer the own folder missing, met by git, the trailers read or the index step, as folder-gone; an index-not-set error names the commit the branch stands at before it; another folder missing stays the failure — src/report/git_folder_gone_tests.rs::snapshot_failure_distinguishes_the_own_folder
