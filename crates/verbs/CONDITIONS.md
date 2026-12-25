# verbs

## skip_gone_folder

- A listed folder whose read fails is skipped only when its presence is Gone or it holds no folder record; present, unreachable or any other presence error stays the read's error — src/folder_records/skip_gone_folder_tests.rs::skip_gone_folder_skips_a_gone_or_record_less_folder

## locked_act_waiting

- Return the failed intent closed by recovery beside the successful act answer — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[open intent, act succeeds]
- Return the failed intent closed by recovery beside the act's refusal — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[open intent, act refuses]
- Return an empty recovered record list when there is no open intent — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[no open intent]
- On a stopped recovery, answer the oplog refusal without running the act and return the intents recovery closed — src/lock/locked_act_waiting_tests.rs::the_records_recover_closed_come_back_beside_the_answer[recovery stops after closing]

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

## decode_config

- Decode an absent or present checkpoint remote and refuse a non-string, empty or dash-led one — src/config/decode_config_tests.rs::checkpoint_remote_is_optional_and_must_be_a_string

## encode_config

- Encode a set checkpoint remote after join_wait_seconds and omit an unset one — src/config/encode_config_tests.rs::checkpoint_remote_is_written_only_when_set_after_join_wait

## actor_for

- An agent verb in a checkout acts as the branch without refs/heads/, and refuses --actor as usage — src/context/actor_for_tests.rs::an_agent_verb_in_a_checkout_acts_as_its_branch_and_takes_no_actor

## branch_short_name

- Drop one leading refs/heads/ and nothing else — src/context/branch_short_name_tests.rs::a_checkout_branch_is_named_without_its_heads_prefix_only

## own_usage_report

- Drop the list of every verb and join's --with form — src/args/own_usage_report_tests.rs::a_checkout_usage_answer_names_its_own_verb_only

## folder_record_of

- Answer the record of a zone, request or attempt folder — src/context/folder_record_of_tests.rs::a_folder_answers_its_record_and_a_checkout_is_refused_naming_its_path[zone, request, attempt]
- Refuse a checkout as CheckoutFolder naming the folder's top — src/context/folder_record_of_tests.rs::a_folder_answers_its_record_and_a_checkout_is_refused_naming_its_path[checkout]

## lock_name_for

- Answer the join lock named after the branch for a verb that locks a branch — src/lock/lock_name_for_tests.rs::branch_takes_the_join_lock_named_after_the_branch

## PUSH_SPEC

- List push after publish-hotfix and before rereview — src/args/verbs_tests.rs::built_verbs_are_listed_alphabetically
- Make push a harness verb under the branch lock that needs the config — src/args/verbs_tests.rs::push_is_a_harness_verb_under_the_branch_lock_that_needs_the_config
