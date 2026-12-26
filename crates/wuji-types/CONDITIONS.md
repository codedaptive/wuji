# wuji-types conditions

## Oid

- Equal ids occupy one hash set entry — src/oid_tests.rs::equal_ids_hash_as_one
- Ids sort by hexadecimal text — src/oid_tests.rs::orders_by_hex_text

## Oid::parse

- Accept 40 lowercase hex digits — src/oid_parse_tests.rs::accepts_40_and_64_lowercase_hex
- Accept 64 lowercase hex digits — src/oid_parse_tests.rs::accepts_40_and_64_lowercase_hex
- Reject empty input — src/oid_parse_tests.rs::refuses_wrong_lengths
- Reject lengths 39 and 41 — src/oid_parse_tests.rs::refuses_wrong_lengths
- Reject lengths 63 and 65 — src/oid_parse_tests.rs::refuses_wrong_lengths
- Reject uppercase — src/oid_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject non-hex letters — src/oid_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject leading and trailing spaces — src/oid_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject a trailing newline — src/oid_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Quote HEAD in a refusal with no arguments or exit code — src/oid_parse_tests.rs::refusal_names_the_text_with_no_code_or_args

## Oid::as_str

- Return the parsed hexadecimal text — src/oid_as_str_tests.rs::as_str_is_the_parsed_hex

## Oid::is_zero

- Return true for 40 zeros — src/oid_is_zero_tests.rs::is_zero_only_for_all_zero_ids
- Return true for 64 zeros — src/oid_is_zero_tests.rs::is_zero_only_for_all_zero_ids
- Return false when any digit is not zero — src/oid_is_zero_tests.rs::is_zero_only_for_all_zero_ids
- Return false for an ordinary id — src/oid_is_zero_tests.rs::is_zero_only_for_all_zero_ids

## Oid::short_id

- Return the first 12 hex digits of a 40-digit id — src/oid_short_id_tests.rs::short_id_is_the_first_12_hex_digits
- Return the first 12 hex digits of a 64-digit id — src/oid_short_id_tests.rs::short_id_is_the_first_12_hex_digits

## Display for Oid

- Print the hex alone or inside a format string — src/oid_display_tests.rs::display_prints_the_hex

## PatchId

- Equal ids occupy one hash set entry — src/patch_id_tests.rs::equal_ids_hash_as_one
- Ids sort by hexadecimal text — src/patch_id_tests.rs::orders_by_hex_text

## PatchId::parse

- Accept 40 lowercase hex digits — src/patch_id_parse_tests.rs::accepts_40_and_64_lowercase_hex
- Accept 64 lowercase hex digits — src/patch_id_parse_tests.rs::accepts_40_and_64_lowercase_hex
- Reject empty input — src/patch_id_parse_tests.rs::refuses_wrong_lengths
- Reject lengths 39 and 41 — src/patch_id_parse_tests.rs::refuses_wrong_lengths
- Reject lengths 63 and 65 — src/patch_id_parse_tests.rs::refuses_wrong_lengths
- Reject uppercase — src/patch_id_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject non-hex letters — src/patch_id_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject leading and trailing spaces — src/patch_id_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Reject a trailing newline — src/patch_id_parse_tests.rs::refuses_uppercase_non_hex_and_whitespace
- Quote HEAD and state the patch id format without arguments or exit code — src/patch_id_parse_tests.rs::refusal_names_a_patch_id_and_the_text

## PatchId::as_str

- Return the parsed hexadecimal text — src/patch_id_as_str_tests.rs::as_str_is_the_parsed_hex

## ConfigScope::word

- System gives system — src/config_scope_word_tests.rs::word_is_the_show_scope_name
- Global gives global — src/config_scope_word_tests.rs::word_is_the_show_scope_name
- Local gives local — src/config_scope_word_tests.rs::word_is_the_show_scope_name
- Worktree gives worktree — src/config_scope_word_tests.rs::word_is_the_show_scope_name

## ConfigSetting

- Preserve the value, scope and origin together — gitio src/config_setting_from_vcs_tests.rs::reads_each_answer

## EntryKind

- Commit differs from Other named commit — src/entry_kind_tests.rs::commit_is_not_an_other_named_commit
- Tree differs from Other named tree — src/entry_kind_tests.rs::tree_is_not_an_other_named_tree
- Other names compare case sensitively — src/entry_kind_tests.rs::others_are_equal_only_when_their_names_match
- Cloning preserves an Other name — src/entry_kind_tests.rs::a_clone_equals_its_original

## PathKind

- File, folder and gitlink occupy distinct hash set entries — src/path_kind_tests.rs::the_three_kinds_are_distinct
- A copied folder equals the original and differs from a file — src/path_kind_tests.rs::a_copy_leaves_the_original_usable_and_equal

## GitError

- Matching fields compare equal — src/git_error_tests.rs::equal_when_every_field_matches
- Changing arguments breaks equality — src/git_error_tests.rs::differs_on_any_field
- Changing the exit code breaks equality — src/git_error_tests.rs::differs_on_any_field
- Changing stderr breaks equality — src/git_error_tests.rs::differs_on_any_field
- Can be boxed as a standard error — src/git_error_display_tests.rs::is_a_std_error_showing_its_text

## Display for GitError

- Show the arguments, exit code and stderr without its trailing newline — src/git_error_display_tests.rs::shows_args_exit_code_and_stderr
- Report no exit code when absent — src/git_error_display_tests.rs::shows_no_exit_code_when_code_is_none
- Omit empty arguments for refusals — src/git_error_display_tests.rs::omits_the_args_segment_when_args_are_empty
- Omit empty arguments for exits — src/git_error_display_tests.rs::omits_the_args_segment_when_args_are_empty
- Preserve the message when boxed as a standard error — src/git_error_display_tests.rs::is_a_std_error_showing_its_text

## From<TreeWithPathsAnswerError> for GitError

- Convert an empty-path refusal to its displayed text without arguments or exit code — src/git_error_from_tree_with_paths_answer_error_tests.rs::converts_tree_with_paths_answer_errors
- Use only the unreadable answer message without arguments or exit code — src/git_error_from_tree_with_paths_answer_error_tests.rs::converts_tree_with_paths_answer_errors
- Preserve the wrapped Git error including the trailing newline — src/git_error_from_tree_with_paths_answer_error_tests.rs::converts_tree_with_paths_answer_errors

## From<TreeEntryError> for GitError

- Return a wrapped Git error unchanged — src/git_error_from_tree_entry_error_tests.rs::git_comes_back_unchanged
- Refuse a gitlink as a commit without arguments or exit code — src/git_error_from_tree_entry_error_tests.rs::a_gitlink_is_the_refusal_join_matches
- Refuse a folder as a tree without arguments or exit code — src/git_error_from_tree_entry_error_tests.rs::a_folder_is_a_refusal_naming_a_tree
- Refuse another kind by its supplied name without arguments or exit code — src/git_error_from_tree_entry_error_tests.rs::another_type_is_a_refusal_naming_it_as_found

## GitError::refusal

- Keep the arguments and borrowed message without an exit code — src/git_error_refusal_tests.rs::refusal_has_no_code_and_carries_the_message
- Accept an owned message and empty arguments — src/git_error_refusal_tests.rs::refusal_takes_an_owned_string

## GitError::no_folder

- Build the no-folder refusal: no arguments, no exit code, stderr `no folder at <folder>` — src/git_error_no_folder_tests.rs::no_folder_is_the_no_folder_refusal

## GitError::is_killed_by_signal

- Recognize a numeric signal for the command alone — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Recognize the command and signal after an earlier message — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Reject another command — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Reject a nonnumeric signal — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Reject an exit code even with a signal message — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Reject empty arguments — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Allow the folder option and value to be omitted — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Allow that omission after an earlier message — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Reject the folder option and value alone — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args
- Allow the folder option and value in the message — src/git_error_is_killed_by_signal_tests.rs::is_killed_by_signal_only_for_the_signal_tail_of_its_own_args

## GitError::is_identity_unknown

- Recognize Author identity unknown in stderr — src/git_error_is_identity_unknown_tests.rs::is_identity_unknown_matches_git_stderr
- Recognize Committer identity unknown in stderr — src/git_error_is_identity_unknown_tests.rs::is_identity_unknown_matches_git_stderr
- Recognize unable to auto-detect email address in stderr — src/git_error_is_identity_unknown_tests.rs::is_identity_unknown_matches_git_stderr
- Recognize empty ident name in stderr — src/git_error_is_identity_unknown_tests.rs::is_identity_unknown_matches_git_stderr
- Reject unrelated failures — src/git_error_is_identity_unknown_tests.rs::is_identity_unknown_matches_git_stderr

## GitError::is_pre_push_refusal

- Recognize the failed-to-push last line with exit 1 — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Allow a trailing newline after it — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject another exit code — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject a missing exit code — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject the line when it is not the last — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject a missing space after `to` — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject an unrelated failure — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal
- Reject empty stderr — src/git_error_is_pre_push_refusal_tests.rs::is_pre_push_refusal_reads_the_last_line_of_a_local_hook_refusal

## GitError::is_unavailable

- Reject the bare message with arguments — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject unrelated refusals — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a trailing newline on the bare message — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Recognize a reason with no arguments or exit code — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a reason with arguments — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a reason with an exit code — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a missing space after the colon — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion

## GitError::is_no_folder

- Round trip GitError::no_folder to its folder — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Recognize the no-folder refusal and name its folder — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Keep a trailing newline in the folder — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Name an empty folder — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Reject an exit code — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Reject arguments — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Reject other stderr — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Reject `no folder` without ` at ` — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal
- Reject empty stderr — src/git_error_is_no_folder_tests.rs::is_no_folder_names_the_folder_of_the_no_folder_refusal

## GitError::is_unreachable

- Recognize `Could not read from remote repository` with exit 128 — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Recognize `unable to access '` with exit 128 — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Reject another exit code — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Reject a missing exit code — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Reject an unrelated failure — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Reject `unable to access` without the quote — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote
- Reject empty stderr — src/git_error_is_unreachable_tests.rs::is_unreachable_reads_git_could_not_reach_the_remote

## GitError::unavailable_reason

- Return no reason for the bare message — src/git_error_unavailable_reason_tests.rs::unavailable_reason_only_for_the_reason_form
- Return the entire reason including embedded colons — src/git_error_unavailable_reason_tests.rs::unavailable_reason_only_for_the_reason_form
- Return no reason with arguments — src/git_error_unavailable_reason_tests.rs::unavailable_reason_only_for_the_reason_form
- Return no reason for another refusal — src/git_error_unavailable_reason_tests.rs::unavailable_reason_only_for_the_reason_form

## GitError::signing_failed

- The bare message gives empty output — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Extract the signing output — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Keep embedded and trailing newlines in output — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Accept an empty suffix after the separator — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Reject the bare message with a newline — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Reject a colon without a space — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr
- Reject unrelated text — src/git_error_signing_failed_tests.rs::signing_failed_reads_stderr

## IndexTreeError

- Unmerged paths differ by name — src/index_tree_error_tests.rs::unmerged_differs_on_paths
- Unmerged paths differ by count — src/index_tree_error_tests.rs::unmerged_differs_on_paths
- Unmerged paths differ by order — src/index_tree_error_tests.rs::unmerged_differs_on_paths
- Unmerged differs from a Git error with identical text — src/index_tree_error_tests.rs::unmerged_is_not_a_git_error_with_its_text
- Can be boxed as a standard error — src/index_tree_error_display_tests.rs::a_boxed_std_error_shows_the_unmerged_text

## Display for IndexTreeError

- Quote a single unmerged path — src/index_tree_error_display_tests.rs::one_path_is_named_quoted
- List quoted paths in order separated by commas — src/index_tree_error_display_tests.rs::several_paths_are_named_in_order_joined_by_commas
- Escape newlines and quotes — src/index_tree_error_display_tests.rs::a_newline_and_a_quote_in_a_path_show_escaped
- Display the wrapped Git error — src/index_tree_error_display_tests.rs::git_shows_the_git_errors_text
- Keep the unmerged message when boxed — src/index_tree_error_display_tests.rs::a_boxed_std_error_shows_the_unmerged_text

## TreeEntryError

- Changing the path changes a non-blob error — src/tree_entry_error_tests.rs::not_a_blob_differs_on_path_and_on_kind
- Changing the kind changes a non-blob error — src/tree_entry_error_tests.rs::not_a_blob_differs_on_path_and_on_kind
- A non-blob error differs from a Git error with identical text — src/tree_entry_error_tests.rs::not_a_blob_is_not_a_git_error_with_its_text
- Can be boxed as a standard error — src/tree_entry_error_display_tests.rs::is_a_std_error_showing_the_not_a_blob_text

## Display for TreeEntryError

- Name a gitlink as a commit — src/tree_entry_error_display_tests.rs::a_gitlink_shows_as_a_commit
- Name a folder as a tree — src/tree_entry_error_display_tests.rs::a_folder_shows_as_a_tree
- Use the supplied name for another kind — src/tree_entry_error_display_tests.rs::another_type_shows_as_found
- Escape a newline in the path and a quote in the kind — src/tree_entry_error_display_tests.rs::the_path_and_type_are_quoted_with_escapes
- Display the wrapped Git error — src/tree_entry_error_display_tests.rs::git_shows_the_git_errors_text
- Keep the non-blob message when boxed — src/tree_entry_error_display_tests.rs::is_a_std_error_showing_the_not_a_blob_text

## Display for TreeWithPathsAnswerError

- Show the folder refusal when boxed — src/tree_with_paths_answer_error_display_tests.rs::shows_each_failure
- Prefix an unreadable answer with an explanation when boxed — src/tree_with_paths_answer_error_display_tests.rs::shows_each_failure
- Show the Git error when boxed — src/tree_with_paths_answer_error_display_tests.rs::shows_each_failure

## TreeWithPathsRefusal

- Source and base folder refusals differ on the same path — src/tree_with_paths_refusal_tests.rs::a_folder_in_from_and_a_folder_in_base_on_the_same_path_differ
- Matching variant and path compare equal — src/tree_with_paths_refusal_tests.rs::the_same_variant_on_the_same_path_is_equal
- Different paths compare unequal — src/tree_with_paths_refusal_tests.rs::the_same_variant_on_another_path_differs
- Swapping the folder and inner path changes an overlap — src/tree_with_paths_refusal_tests.rs::an_overlap_with_folder_and_inner_swapped_differs
- Cloning preserves an overlap — src/tree_with_paths_refusal_tests.rs::a_clone_is_equal_to_its_original

## Display for TreeWithPathsRefusal

- Identify a source folder as not a file entry — src/tree_with_paths_refusal_display_tests.rs::a_folder_in_from_is_not_a_file_entry
- Identify a base folder as not a file entry — src/tree_with_paths_refusal_display_tests.rs::a_folder_in_base_is_not_a_file_entry
- Keep spaces and escape embedded quotes — src/tree_with_paths_refusal_display_tests.rs::a_quoted_and_spaced_path_shows_escaped
- List the containing folder before the inner path — src/tree_with_paths_refusal_display_tests.rs::an_overlap_names_folder_then_inner
- Explain that a trailing slash names children — src/tree_with_paths_refusal_display_tests.rs::a_path_ending_in_a_slash_names_a_folders_children
- Explain why a parent component differs from Git storage — src/tree_with_paths_refusal_display_tests.rs::a_path_not_as_git_stores_it_says_so
- Explain why a leading slash differs from Git storage — src/tree_with_paths_refusal_display_tests.rs::a_leading_slash_is_not_as_git_stores_it
- Identify an empty path — src/tree_with_paths_refusal_display_tests.rs::an_empty_path_is_not_usable
- Identify and escape a NUL — src/tree_with_paths_refusal_display_tests.rs::a_path_holding_a_nul_says_so
- On Unix replace invalid UTF-8 while showing an escaped NUL — src/tree_with_paths_refusal_display_tests.rs::a_non_utf8_path_holding_a_nul_shows_lossily

## Version

- Major takes precedence over minor — src/version_tests.rs::orders_by_major_then_minor_then_patch
- Minor takes precedence over patch — src/version_tests.rs::orders_by_major_then_minor_then_patch
- Patch breaks a tie — src/version_tests.rs::orders_by_major_then_minor_then_patch
- Identical components compare equal — src/version_tests.rs::orders_by_major_then_minor_then_patch
- A copy equals the original — src/version_tests.rs::is_copy

## Version::parse

- Parse a plain Git release — src/version_parse_tests.rs::parses_plain_release
- Ignore the Apple build suffix — src/version_parse_tests.rs::parses_apple_build
- Ignore the Windows build suffix — src/version_parse_tests.rs::parses_windows_build
- Default an absent patch to zero — src/version_parse_tests.rs::missing_patch_is_zero
- Reject a signed major — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject a signed minor — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject unrelated text — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject empty input — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject invalid UTF-8 — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject a missing minor — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject a banner without numbers — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Reject a missing git prefix — src/version_parse_tests.rs::refuses_garbage_empty_non_utf8_and_missing_minor
- Include the rejected text without arguments or exit code — src/version_parse_tests.rs::refusal_names_the_text_found

## Version::FLOOR

- The minimum version is 2.46.0 — src/version_floor_tests.rs::floor_is_2_46_0

## Version::floor_refusal

- Report Apple Git as 2.45.4 without its suffix and require 2.46 — src/version_floor_refusal_tests.rs::floor_refusal_names_the_version_found_and_the_floor
- Report 2.45.99 and require 2.46 — src/version_floor_refusal_tests.rs::floor_refusal_names_the_version_found_and_the_floor
- Keep the zero patch in 2.45.0 and require 2.46 — src/version_floor_refusal_tests.rs::floor_refusal_names_the_version_found_and_the_floor
- Report 1.99.0 and require 2.46 — src/version_floor_refusal_tests.rs::floor_refusal_names_the_version_found_and_the_floor
- Refusals have no arguments or exit code — src/version_floor_refusal_tests.rs::floor_refusal_names_the_version_found_and_the_floor

## path_text

- Keep spaces — src/path_text_tests.rs::converts_path_to_text
- Keep a leading dash — src/path_text_tests.rs::converts_path_to_text
- Join nested components with a slash — src/path_text_tests.rs::converts_path_to_text
- Keep a trailing slash — src/path_text_tests.rs::converts_path_to_text
- Keep a leading dot component — src/path_text_tests.rs::converts_path_to_text
- Keep an interior dot component — src/path_text_tests.rs::converts_path_to_text
- Convert backslashes to slashes on Windows — src/path_text_tests.rs::converts_path_to_text
- Keep backslashes on Unix — src/path_text_tests.rs::converts_path_to_text
- Refuse non-UTF-8 paths with a path diagnostic and no arguments or exit code — src/path_text_tests.rs::converts_path_to_text

## git_path

- Outside Windows keep a verbatim drive prefix — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only
- Outside Windows keep an ordinary absolute path — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only
- Keep non-Unicode paths on both platforms — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only
- On Windows strip a verbatim drive prefix — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only
- On Windows convert verbatim UNC to ordinary UNC — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only
- On Windows keep ordinary drive paths — src/git_path_tests.rs::git_path_strips_verbatim_prefixes_on_windows_only

## git_reads_absolute

- On Unix treat a path as absolute if and only if it starts with `/` — src/git_reads_absolute_tests.rs::git_reads_absolute_judges_by_text_under_each_os
- On Windows treat a leading `/` or `\` as absolute, including UNC and `\\?\` forms — src/git_reads_absolute_tests.rs::git_reads_absolute_judges_by_text_under_each_os
- On Windows treat an ASCII drive letter followed by `:` and `/` or `\` as absolute — src/git_reads_absolute_tests.rs::git_reads_absolute_judges_by_text_under_each_os
- Treat a drive-relative path (`C:x`), a bare drive (`C:`), a non-letter or non-ASCII drive and a plain relative path as not absolute — src/git_reads_absolute_tests.rs::git_reads_absolute_judges_by_text_under_each_os
- Judge only the text and the OS passed in, never the host OS — src/git_reads_absolute_tests.rs::git_reads_absolute_judges_by_text_under_each_os

## realpath_forgiving

- Resolve the longest accepted prefix and keep the missing tail — src/realpath_forgiving_tests.rs::realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix
- Resolve `..` in an accepted prefix — src/realpath_forgiving_tests.rs::realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix
- Return the canonical answer when the whole path resolves — src/realpath_forgiving_tests.rs::realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix
- Keep the path as given when no prefix resolves — src/realpath_forgiving_tests.rs::realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix
- On Windows replace backslashes with forward slashes in UTF-8 paths — src/realpath_forgiving_tests.rs::realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix

## strip_verbatim

- Strip a verbatim uppercase drive prefix — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Strip a verbatim lowercase drive prefix — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Accept a bare verbatim drive letter and colon — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Restore the network prefix on verbatim UNC paths — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave drive-relative paths alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Reject a digit as a drive letter — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave volume identifiers alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave device paths alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave ordinary drive paths alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave ordinary UNC paths alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes
- Leave Unix paths alone — src/strip_verbatim_tests.rs::strip_verbatim_strips_only_verbatim_drive_and_unc_prefixes

## dropped_as_emptied

- Drop a commit when the merged tree equals the running tip's tree and the source changed its parent's tree — src/dropped_as_emptied_tests.rs::dropped_as_emptied
- Keep a commit already empty at its source — src/dropped_as_emptied_tests.rs::dropped_as_emptied
- Keep a commit whose merged tree differs from the running tip's tree without reading the parent — src/dropped_as_emptied_tests.rs::dropped_as_emptied
- Return the parent read's error unchanged — src/dropped_as_emptied_tests.rs::dropped_as_emptied

## drop_nested_paths

- Drop a path under another listed path at a '/' boundary — src/drop_nested_paths_tests.rs::drop_nested_paths
- Keep a path that only shares a name prefix with another, such as ab beside a — src/drop_nested_paths_tests.rs::drop_nested_paths
- Keep equal paths, both of them — src/drop_nested_paths_tests.rs::drop_nested_paths
- Keep a path under a trailing-slash parent, such as a/b beside a/ — src/drop_nested_paths_tests.rs::drop_nested_paths
- Drop a trailing-slash path under its bare parent, such as a/ beside a — src/drop_nested_paths_tests.rs::drop_nested_paths
- Return empty for the empty list — src/drop_nested_paths_tests.rs::drop_nested_paths

## line_diff

- Return no hunks for equal inputs — src/line_diff_tests.rs::line_diff
- Return no hunks for two empty inputs — src/line_diff_tests.rs::line_diff
- Add all lines in one hunk when the old input is empty — src/line_diff_tests.rs::line_diff
- Remove all lines in one hunk when the new input is empty — src/line_diff_tests.rs::line_diff
- Replace a middle line in one hunk — src/line_diff_tests.rs::line_diff
- Locate an insertion between two lines — src/line_diff_tests.rs::line_diff
- Locate a deletion between two lines — src/line_diff_tests.rs::line_diff
- Return two ordered hunks for changes separated by unchanged lines — src/line_diff_tests.rs::line_diff
- Count a final line gaining a newline as changed — src/line_diff_tests.rs::line_diff
- Count a final line losing a newline as changed — src/line_diff_tests.rs::line_diff
- Group a replacement and an adjacent insertion in one hunk — src/line_diff_tests.rs::line_diff
- Return a shortest edit script for Myers’s ABCABBA to CBABAC example — src/line_diff_tests.rs::line_diff
- Pin the edit script for repeated lines — src/line_diff_tests.rs::line_diff_script_is_pinned
- Pin the edit script for a long input with many unique replacements — src/line_diff_tests.rs::line_diff_script_is_pinned
- Pin the edit script for a fully rewritten input — src/line_diff_tests.rs::line_diff_script_is_pinned
- Pin the edit script for a long repetitive input — src/line_diff_tests.rs::line_diff_script_is_pinned

## split_lines

- Return no lines for empty input — src/split_lines_tests.rs::split_lines
- Keep each line’s newline — src/split_lines_tests.rs::split_lines
- Keep a final line without a newline — src/split_lines_tests.rs::split_lines
- Count a blank line as a line — src/split_lines_tests.rs::split_lines

## LineHunk

- Compare hunks by their old and new start positions and line counts — src/line_diff_tests.rs::line_diff

## Display for OplogError

- Name a malformed log line and say repair that line — src/oplog_error_display_tests.rs::malformed_line_names_the_line_and_says_repair
- Name the reason of malformed data with no line and say check what wrote it — src/oplog_error_display_tests.rs::malformed_without_line_names_the_reason_and_says_check
- Name the path and the cause of a file system failure — src/oplog_error_display_tests.rs::io_names_the_path_and_the_cause
- Show the Git error and say fix it — src/oplog_error_display_tests.rs::git_shows_git_error_and_says_fix
- Name the op, its key and each ref's planned and actual values when mixed — src/oplog_error_display_tests.rs::mixed_names_op_key_and_each_ref_with_its_values
- Name a bad move's ref quoted, and the reason — src/oplog_error_display_tests.rs::bad_move_names_the_quoted_ref_and_the_reason
- Show an empty bad-move ref name as empty quotes — src/oplog_error_display_tests.rs::bad_move_shows_an_empty_ref_name_as_empty_quotes
- Name a protected delete's ref, its value and its protector — src/oplog_error_display_tests.rs::protected_delete_names_the_ref_its_value_and_the_protector
- Name both values of a protected move and say fast-forward only — src/oplog_error_display_tests.rs::protected_move_names_both_values_and_says_fast_forward_only
- Join the refs that have nothing to undo — src/oplog_error_display_tests.rs::nothing_to_undo_joins_the_refs
- Name the logged op and actor that moved a ref since — src/oplog_error_display_tests.rs::moved_since_by_a_logged_op_names_that_op_and_its_actor
- Say no logged op explains a move made outside Wuji — src/oplog_error_display_tests.rs::moved_since_outside_wuji_says_no_logged_op_explains_it
- Name an unknown op and say find it with ccwuji log — src/oplog_error_display_tests.rs::unknown_op_names_the_op_and_says_find_it_with_ccwuji_log
- Name the ref and the op whose value is unknown — src/oplog_error_display_tests.rs::value_unknown_names_the_ref_and_the_op
- Name an op with no open intent and say find it in the log file — src/oplog_error_display_tests.rs::not_open_names_the_op_and_says_find_it_in_the_log_file
- Name the lock's holder and since, and say wait — src/oplog_error_display_tests.rs::lock_names_the_holder_and_since_and_says_wait
- Show a step's refusal as given — src/oplog_error_display_tests.rs::step_refused_displays_why_as_given
- Name an evidence record's ref — src/oplog_error_display_tests.rs::evidence_record_names_the_ref

## Error::source for OplogError

- Give the inner io error for Io — src/oplog_error_source_tests.rs::io_source_is_the_inner_io_error
- Give the Git error for Git — src/oplog_error_source_tests.rs::git_source_is_the_git_error
- Give the lock error for Lock — src/oplog_error_source_tests.rs::lock_source_is_the_lock_error
- Give none for Malformed and Mixed — src/oplog_error_source_tests.rs::malformed_and_mixed_have_no_source
- Give none for BadMove — src/oplog_error_source_tests.rs::bad_move_has_no_source
- Give none for the protect, undo, restore and step refusals — src/oplog_error_source_tests.rs::protect_undo_restore_and_step_refusals_have_no_source

## recover_fold

- Answer every record in order when all settled and the hold succeeded — src/recover_fold_tests.rs::all_ok_answers_every_record
- Answer no records when nothing settled and the hold succeeded — src/recover_fold_tests.rs::empty_with_held_ok_answers_empty
- Stop with the hold's error and no closed records when nothing settled — src/recover_fold_tests.rs::empty_with_held_err_answers_the_held_error
- Stop with the first settled error and keep every closed record in order, those after it included — src/recover_fold_tests.rs::first_err_wins_and_every_ok_is_kept_in_order
- Prefer a settled error over the hold's error — src/recover_fold_tests.rs::settled_err_wins_over_the_held_err

## Display for RecoverStopped

- Show the error's text and nothing of the closed records — src/recover_stopped_display_tests.rs::recover_stopped_display_shows_the_error

## Error::source for RecoverStopped

- Give the error, whose own source chain continues — src/recover_stopped_source_tests.rs::recover_stopped_source_is_the_error

## LockError::removed_guards

- Give a Held refusal's guards in order — src/lock_error_removed_guards_tests.rs::held_gives_both_guards_in_order
- Give an Io refusal's one guard — src/lock_error_removed_guards_tests.rs::io_gives_its_one_guard
- Give none for a variant that carries no list — src/lock_error_removed_guards_tests.rs::bad_name_gives_none

## LockError::with_removed_guards

- Give Contended the list — src/lock_error_with_removed_guards_tests.rs::contended_gains_the_list
- Keep TakeoverInProgress's path and holder and give it the list — src/lock_error_with_removed_guards_tests.rs::takeover_in_progress_keeps_path_and_holder_and_gains_the_list
- Keep Held's path and holder and give it the list — src/lock_error_with_removed_guards_tests.rs::held_keeps_path_and_holder_and_gains_the_list
- Keep Malformed's path and reason and give it the list — src/lock_error_with_removed_guards_tests.rs::malformed_keeps_path_and_reason_and_gains_the_list
- Keep Io's path and source and give it the list — src/lock_error_with_removed_guards_tests.rs::io_keeps_path_and_source_and_gains_the_list
- Return a variant that carries no list unchanged — src/lock_error_with_removed_guards_tests.rs::bad_name_is_unchanged

## Display for LockError

- Name each removed guard after the refusal, and nothing when none was removed — src/lock_error_display_tests.rs::lock_error_display_names_removed_guards
- Name a held lock's path and holder and say wait — src/lock_error_display_tests.rs::held_names_holder_path_and_says_wait
- Name a takeover guard, its holder and how to remove it — src/lock_error_display_tests.rs::takeover_in_progress_names_guard_holder_and_removal
- Name the holder of a lock that is not ours — src/lock_error_display_tests.rs::not_ours_with_holder_names_holder
- Say there is no lock file when a lock that is not ours has none — src/lock_error_display_tests.rs::not_ours_without_file_says_no_lock_file
- Name a contended lock's path and say try again — src/lock_error_display_tests.rs::contended_names_path_and_says_try_again
- Name a bad zone name and both naming rules — src/lock_error_display_tests.rs::bad_name_names_the_name_and_both_rules
- Name the reason a record was refused — src/lock_error_display_tests.rs::bad_record_names_the_reason
- Name a malformed lock file's path and reason — src/lock_error_display_tests.rs::malformed_names_path_and_reason
- Name the reason of a malformed record with no file — src/lock_error_display_tests.rs::malformed_without_path_names_reason
- Name why the host name is unknown — src/lock_error_display_tests.rs::host_unknown_names_the_reason
- Name the path and the cause of a file system failure — src/lock_error_display_tests.rs::io_names_path_and_cause

## Error::source for LockError

- Give the inner io error for Io — src/lock_error_source_tests.rs::io_source_is_the_inner_io_error
- Give none for every other variant — src/lock_error_source_tests.rs::non_io_variants_have_no_source

## Display for RenameError

- Read each variant as written — src/rename_error_display_tests.rs::each_variant_reads_as_written

## Error::source for RenameError

- Give the inner error for Io, Lock and Oplog — src/rename_error_source_tests.rs::io_lock_and_oplog_expose_their_inner_error
- Give none for the folder refusals — src/rename_error_source_tests.rs::the_folder_refusals_have_no_source

## MAX_NAME_BYTES

- Both names have a 100-byte limit — src/locks/max_name_bytes_tests.rs::max_name_bytes_is_100_at_the_crate_root

## folder_id_is_valid

- Accept 1 through 100 printable ASCII bytes including spaces and leading dots — src/locks/folder_id_is_valid_tests.rs::folder_id_is_valid_accepts_and_refuses["a".repeat(100).as_str()]
- Reject empty and overlong ids — src/locks/folder_id_is_valid_tests.rs::folder_id_is_valid_accepts_and_refuses[""]
- Reject dot, dot-dot, separators, controls and non-ASCII — src/locks/folder_id_is_valid_tests.rs::folder_id_is_valid_accepts_and_refuses[".."]

## lock_file_name

- Name the land, rename, folders and oplog locks and a valid 100-byte Join or Folder id — src/locks/lock_file_name_tests.rs::lock_file_name_names_each_lock_and_refuses_bad_ids[LockName::Join("a".repeat(100))]
- Refuse an invalid Join zone or Folder id with BadName naming it — src/locks/lock_file_name_tests.rs::lock_file_name_names_each_lock_and_refuses_bad_ids["a/b"]

## lock_name_is_queued

- Queue Join, Folders and Folder; not Oplog, Land or Rename — src/locks/lock_name_is_queued_tests.rs::lock_name_is_queued_classifies_each_variant[LockName::Folders]

## lock_wait_bound

- Bound Oplog at 10 seconds whatever the wait — src/locks/lock_wait_bound_tests.rs::lock_wait_bound_applies_each_locks_wait_policy[LockName::Oplog]
- Bound a queued name by the wait asked — src/locks/lock_wait_bound_tests.rs::lock_wait_bound_applies_each_locks_wait_policy[LockName::Folders]
- Give no bound for Land and Rename — src/locks/lock_wait_bound_tests.rs::lock_wait_bound_applies_each_locks_wait_policy[LockName::Land]

## zone_is_valid

- Accept 1 through 100 ASCII letters, digits, hyphens, underscores and noninitial dots — src/locks/zone_is_valid_tests.rs::zone_is_valid_accepts_exactly_100_bytes["A-1._"]
- Reject empty and longer names — src/locks/zone_is_valid_tests.rs::zone_is_valid_accepts_exactly_100_bytes[&"a".repeat(101)]
- Reject leading dots, separators, controls, spaces and non-ASCII — src/locks/zone_is_valid_tests.rs::zone_is_valid_accepts_exactly_100_bytes[".x"]

## branch_lock_key

- Keep a name already meeting the zone rule as its own key — src/locks/branch_lock_key_tests.rs::branch_lock_key_maps_each_byte_and_cuts_to_100["main"]
- Replace each byte outside ASCII letters, digits, hyphens, underscores and dots with an underscore, so a/b and a_b share a key — src/locks/branch_lock_key_tests.rs::branch_lock_key_maps_each_byte_and_cuts_to_100["a/b"], src/locks/branch_lock_key_tests.rs::branch_lock_key_maps_each_byte_and_cuts_to_100["a_b"]
- Replace each byte of a multi-byte character, so é gives two underscores — src/locks/branch_lock_key_tests.rs::branch_lock_key_maps_each_byte_and_cuts_to_100["é"]
- Cut the key to 100 bytes — src/locks/branch_lock_key_tests.rs::branch_lock_key_maps_each_byte_and_cuts_to_100[&long_name]

## ChangeId::parse

- Preserve exactly 32 letters k through z — src/change_id/change_id_parse_tests.rs::accepts_32_letters_k_to_z_keeping_text
- Refuse empty, short and long input naming the text — src/change_id/change_id_parse_tests.rs::accepts_32_letters_k_to_z_keeping_text["kzlymxnwovpuqtrssrtqupvowxnymlz"]
- Refuse letters outside k through z, uppercase, hex digits and non-ASCII — src/change_id/change_id_parse_tests.rs::accepts_32_letters_k_to_z_keeping_text["jzlymxnwovpuqtrssrtqupvowxnymlzk"]

## ChangeId::as_str

- Borrow the encoded text unchanged — src/change_id/change_id_as_str_tests.rs::gives_the_text

## ChangeId::from_bytes

- Map every nibble from zero to fifteen to z through k, high first — src/change_id/change_id_from_bytes_tests.rs::every_nibble_value_has_its_letter[[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xff, 0, 0, 0, 0, 0, 0, 0x5a]]
- Encode zero and maximal 128-bit values as 32 letters — src/change_id/change_id_from_bytes_tests.rs::every_nibble_value_has_its_letter[[0xff; 16]]

## ChangeId::to_bytes

- Decode all 16 bytes in order — src/change_id/change_id_to_bytes_tests.rs::hand_written_id_gives_its_bytes
- Round trip every byte value at every position — src/change_id/change_id_to_bytes_tests.rs::from_bytes_then_to_bytes_returns_the_input

## Display for ChangeId

- Display only the 32 letters — src/change_id/change_id_display_tests.rs::prints_the_32_chars

## Display for ChangeIdError

- Malformed names text and reason — src/change_id/change_id_error_display_tests.rs::malformed_names_text_and_reason
- Random names the source and cause — src/change_id/change_id_error_display_tests.rs::random_names_the_random_source_and_the_cause

## Error::source for ChangeIdError

- Random exposes the IO error — src/change_id/change_id_error_source_tests.rs::random_source_is_the_inner_io_error
- Malformed has no source — src/change_id/change_id_error_source_tests.rs::malformed_has_no_source

## pick_wuji_trailers

- Missing and foreign fields are absent — src/trailers/pick_wuji_trailers_tests.rs::all_three_present_fill_each_field[vec![("Change-Id", "bad"), ("Signed-off-by", "A")]]
- Read Wuji and Mortar fields case-insensitively, last of selected spelling wins — src/trailers/pick_wuji_trailers_tests.rs::all_three_present_fill_each_field[vec![("Wuji-Request", "a"), ("WUJI-REQUEST", "b"), ("Mortar-Request", "c"), ("Mortar-Zone", "z")]]
- Prefer Wuji per field even over a malformed Mortar ID — src/trailers/pick_wuji_trailers_tests.rs::all_three_present_fill_each_field[vec![("wuji-change-id", A), ("WUJI-CHANGE-ID", B), ("Mortar-Change-Id", "bad")]]
- Refuse a malformed Wuji-Change-Id on its own — src/trailers/pick_wuji_trailers_tests.rs::malformed_then_valid_change_id_is_refused_naming_the_bad_one[("Wuji-Change-Id", &pairs[..1])]
- Refuse a malformed Wuji-Change-Id even before a valid one — src/trailers/pick_wuji_trailers_tests.rs::malformed_then_valid_change_id_is_refused_naming_the_bad_one[("Wuji-Change-Id", &pairs[..])]
- Refuse a malformed Mortar-Change-Id on its own — src/trailers/pick_wuji_trailers_tests.rs::malformed_then_valid_change_id_is_refused_naming_the_bad_one[("Mortar-Change-Id", &pairs[..1])]
- Refuse a malformed Mortar-Change-Id even before a valid one — src/trailers/pick_wuji_trailers_tests.rs::malformed_then_valid_change_id_is_refused_naming_the_bad_one[("Mortar-Change-Id", &pairs[..])]

## trailer_value

- Last whole case-insensitive Wuji key wins — src/trailers/trailer_value_tests.rs::new_spelling_wins_else_old["repeated new, last wins"]
- Fall back to last Mortar key or None — src/trailers/trailer_value_tests.rs::new_spelling_wins_else_old["repeated old, last wins"]

## squash_of_pair

- Write Wuji-Squash-Of and preserve the 40-character value — src/trailers/squash_of_pair_tests.rs::writes_wuji_spelling_and_round_trips["0123456789abcdef0123456789abcdef01234567"]
- Write Wuji-Squash-Of and preserve the 64-character value — src/trailers/squash_of_pair_tests.rs::writes_wuji_spelling_and_round_trips["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"]

## squash_of_value

- Prefer Wuji-Squash-Of without parsing the value — src/trailers/squash_of_value_tests.rs::new_spelling_wins_else_old["malformed new"]
- Fall back to Mortar-Squash-Of or None — src/trailers/squash_of_value_tests.rs::new_spelling_wins_else_old["old only"]

## wuji_trailer_pairs

- Write only Wuji keys in change ID, request, zone order — src/trailers/wuji_trailer_pairs_tests.rs::all_three_in_order[full.clone()]
- Omit each absent field and write nothing for empty input — src/trailers/wuji_trailer_pairs_tests.rs::all_three_in_order[WujiTrailers::default()]

## Display for WujiTrailerError

- Identify git trailer failures with git's text — src/trailers/wuji_trailer_error_display_tests.rs::git_says_trailers_failed_with_gits_text
- Show the change ID refusal — src/trailers/wuji_trailer_error_display_tests.rs::change_id_is_the_refusal_text

## Error::source for WujiTrailerError

- Expose the git error — src/trailers/wuji_trailer_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the change ID error — src/trailers/wuji_trailer_error_source_tests.rs::change_id_source_is_the_inner_change_id_error

## parse_json

- Decode null, booleans, strings and unsigned integers through u64 max — src/json/parse_json_tests.rs::scalars
- Preserve nesting, key order and repeated keys — src/json/parse_json_tests.rs::scalars
- Reject invalid numbers, malformed JSON and trailing text — src/json/parse_json_tests.rs::scalars["{} x"]
- Distinguish incomplete input — src/json/parse_json_tests.rs::scalars["nul"]

## parse_json_string

- Read through closing quote and return next byte offset — src/json/parse_json_string_tests.rs::plain_string_and_end_position
- Decode escapes and surrogate pairs — src/json/parse_json_string_tests.rs::plain_string_and_end_position
- Refuse bad escapes, lone surrogates and raw controls — src/json/parse_json_string_tests.rs::plain_string_and_end_position
- Report incomplete strings separately — src/json/parse_json_string_tests.rs::plain_string_and_end_position["\"abc"]

## write_json_string

- Append quoted text preserving Unicode — src/json/write_json_string_tests.rs::plain_text_is_quoted
- Escape quotes, backslash and controls — src/json/write_json_string_tests.rs::plain_text_is_quoted

## write_json_strings

- Append a bracketed array of quoted items, comma-separated with no spaces, in order — src/json/write_json_strings_tests.rs::write_json_strings_rows
- Append `[]` for an empty list — src/json/write_json_strings_tests.rs::write_json_strings_rows[[]]

## check_full_ref_name

- Accept a name starting refs/ — src/op/check_full_ref_name_tests.rs::check_full_ref_name
- Refuse any other name with NotFullRefName — src/op/check_full_ref_name_tests.rs::check_full_ref_name

## NotFullRefName

- Display reads "not a full ref name" — src/op/not_full_ref_name_display_tests.rs::not_full_ref_name

## check_ref_moves

- Report BadMove for an empty name — src/op/check_ref_moves_tests.rs::check_ref_moves
- Report BadMove for a name containing NUL — src/op/check_ref_moves_tests.rs::check_ref_moves
- Report BadMove for a name outside refs/ — src/op/check_ref_moves_tests.rs::check_ref_moves
- Accept all full names — src/op/check_ref_moves_tests.rs::check_ref_moves
- Name the first bad move and give its reason — src/op/check_ref_moves_tests.rs::check_ref_moves

## ref_format_verdict

- Accept a well-formed name — src/op/ref_format_verdict_tests.rs::ref_format_verdict
- Report BadMove with the name and reason when Git refuses it — src/op/ref_format_verdict_tests.rs::ref_format_verdict

## check_ref_names

- Reject a short name before checking any formats — src/op/check_ref_names_tests.rs::check_ref_names
- Report BadMove when the format check returns false — src/op/check_ref_names_tests.rs::check_ref_names
- Preserve a format check error in OplogError::Git — src/op/check_ref_names_tests.rs::check_ref_names
- Accept well-formed names with one format check per move in order — src/op/check_ref_names_tests.rs::check_ref_names

## move_changes

- Return false for deleting an absent ref — src/op/move_changes_tests.rs::move_changes
- Return true for creating a ref with a nonzero target — src/op/move_changes_tests.rs::move_changes
- Return false for equal old and new values — src/op/move_changes_tests.rs::move_changes
- Return true for different old and new values — src/op/move_changes_tests.rs::move_changes

## protected_move_verdict

- Refuse a zero target even when the ref is absent — src/op/protected_move_verdict_tests.rs::protected_move_verdict
- Allow a nonzero target when the ref is absent — src/op/protected_move_verdict_tests.rs::protected_move_verdict
- Allow the current nonzero target — src/op/protected_move_verdict_tests.rs::protected_move_verdict
- Allow a fast-forward when the merge base is the current value — src/op/protected_move_verdict_tests.rs::protected_move_verdict
- Refuse other moves whether the merge base differs or is absent — src/op/protected_move_verdict_tests.rs::protected_move_verdict
- Report Protected with the ref name, current value, new value and protector on refusal — src/op/protected_move_verdict_tests.rs::protected_move_verdict

## check_protected_moves

- Skip unguarded moves without reading the ref — src/op/check_protected_moves_tests.rs::check_protected_moves
- Use the first matching guard for a protected ref — src/op/check_protected_moves_tests.rs::check_protected_moves
- Allow a fast-forward when the merge base of current and new equals current — src/op/check_protected_moves_tests.rs::check_protected_moves
- Refuse a non-fast-forward with Protected and stop before later reads — src/op/check_protected_moves_tests.rs::check_protected_moves
- Allow creation without looking up a merge base — src/op/check_protected_moves_tests.rs::check_protected_moves
- Allow an unchanged value without looking up a merge base — src/op/check_protected_moves_tests.rs::check_protected_moves
- Refuse deletion without looking up a merge base even when the ref is absent — src/op/check_protected_moves_tests.rs::check_protected_moves
- Return a ref read error as OplogError::Git — src/op/check_protected_moves_tests.rs::check_protected_moves
- Return a merge base error as OplogError::Git — src/op/check_protected_moves_tests.rs::check_protected_moves

## decide_recovery

- Return Done for an empty list or only unchanged moves — src/op/decide_recovery_tests.rs::decide_recovery
- Return Done when every changing ref reached its target, counting absence as a completed deletion — src/op/decide_recovery_tests.rs::decide_recovery
- Return Failed when there are changing refs but none reached their targets — src/op/decide_recovery_tests.rs::decide_recovery
- Return Mixed when only some changing refs reached their targets — src/op/decide_recovery_tests.rs::decide_recovery

## recovery_outcome

- Return Done and Moved for a Done decision — src/op/recovery_outcome_tests.rs::recovery_outcome
- Return Failed and NotMoved with ref names and observed values in input order for Failed — src/op/recovery_outcome_tests.rs::recovery_outcome
- Return OplogError::Mixed with the operation ID, key and all move and value pairs for Mixed — src/op/recovery_outcome_tests.rs::recovery_outcome

## RecoveryDecision

- Done carries no ref list — src/op/decide_recovery_tests.rs::decide_recovery
- Failed preserves every move and observed value in input order — src/op/decide_recovery_tests.rs::decide_recovery
- Mixed preserves every move and observed value in input order — src/op/decide_recovery_tests.rs::decide_recovery

## build_dir_outcome

- Refuse `../x` without cloning — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a dir climbing out of the folder is refused]
- Refuse an absolute path without cloning — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [an absolute dir is refused]
- Refuse `.` without cloning — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [the folder itself is refused]
- Refuse an empty path without cloning — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [an empty dir is refused]
- Return Absent without cloning when the parent lacks the directory — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a dir the parent lacks is absent]
- Return Absent rather than Kept when only the folder has the directory — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a dir the parent lacks is absent even when the folder has it]
- Refuse a symlink at the parent directory rather than report it absent — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a parent dir that is a symlink is refused]
- Return Kept without cloning when both sides have the directory — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a dir the folder already has is kept]
- Run the clone and return Shared on success — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a clone that works is shared]
- Run the copy and return Copied on success — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a copy that works is copied]
- Return Refused with the clone's error unchanged — src/system/build_dir_outcome_tests.rs::build_dir_outcome_follows_its_checks_in_order [a clone that fails is refused with its reason]

## ancestor_refusal

- Return None when neither side has a symlinked ancestor — src/system/ancestor_refusal_tests.rs::ancestor_refusal_names_the_symlinked_ancestor [no symlinked ancestor on either side]
- Refuse the build directory and name the parent's symlink — src/system/ancestor_refusal_tests.rs::ancestor_refusal_names_the_symlinked_ancestor [the parent's ancestor is a symlink]
- Refuse the build directory and name the folder's symlink — src/system/ancestor_refusal_tests.rs::ancestor_refusal_names_the_symlinked_ancestor [the folder's ancestor is a symlink]
- Name the parent's symlink in the refusal when both sides have one — src/system/ancestor_refusal_tests.rs::ancestor_refusal_names_the_symlinked_ancestor [both sides: the parent's is named]

## DENIED

- Hold the io error text for EACCES on macOS and Linux, Permission denied (os error 13) — src/system/denied_tests.rs::denied_is_the_permission_denied_text

## clonefile_refused

- Put `clonefile refused: ` before a text reason, unchanged — src/system/clonefile_refused_tests.rs::clonefile_refused_names_why [a text why]
- Put `clonefile refused: ` before an io error's own text — src/system/clonefile_refused_tests.rs::clonefile_refused_names_why [an io error why]

## clone_holder_not_made

- Name a holder whose path has a space, give the text reason and say nothing was copied — src/system/clone_holder_not_made_tests.rs::clone_holder_not_made_names_the_holder [a text why, a path with a space]
- Name a nested holder, give the io error's own text and say nothing was copied — src/system/clone_holder_not_made_tests.rs::clone_holder_not_made_names_the_holder [an io error why, a nested path]

## clone_folder_not_opened

- Name a folder whose path has a space, give the text reason and say nothing was copied — src/system/clone_folder_not_opened_tests.rs::clone_folder_not_opened_names_the_folder [a text why, a path with a space]
- Name a nested folder, give the io error's own text and say nothing was copied — src/system/clone_folder_not_opened_tests.rs::clone_folder_not_opened_names_the_folder [an io error why, a nested path]

## measure_entry

- Count a folder's mtime but not its length — src/system/measure_entry_tests.rs::measure_entry [folder]
- Add a file's length — src/system/measure_entry_tests.rs::measure_entry [file]
- Add the length of a link's target text — src/system/measure_entry_tests.rs::measure_entry [link]
- Add the length of any other non-folder entry — src/system/measure_entry_tests.rs::measure_entry [other]
- Cap the byte total at u64::MAX on overflow — src/system/measure_entry_tests.rs::measure_entry [saturation]
- Keep the newest time when the entry's mtime is unknown — src/system/measure_entry_tests.rs::measure_entry [unknown mtime]
- Keep the newest time when the entry is older — src/system/measure_entry_tests.rs::measure_entry [older mtime]
- Record the first known mtime even when it is zero — src/system/measure_entry_tests.rs::measure_entry [first mtime]

## measure_entry_error

- Keep the error's kind — src/system/measure_entry_error_tests.rs::measure_entry_error
- Set the text to `<path>: <the io error's own text>` — src/system/measure_entry_error_tests.rs::measure_entry_error

## ancestor_link_why

- Name the parent's symlink `build` and directory `build/out` and say nothing was copied — src/system/ancestor_link_why_tests.rs::ancestor_link_why_names_the_side_the_link_and_the_dir [parent's]
- Name the folder's symlink `a/b` and directory `a/b/out` and say nothing was copied — src/system/ancestor_link_why_tests.rs::ancestor_link_why_names_the_side_the_link_and_the_dir [folder's]

## link_target_path

- On Unix, keep the target's bytes as given, non-UTF-8 included — src/system/link_target_path_tests.rs::link_target_path_turns_the_link_bytes_into_its_path [non-UTF-8]
- On Windows, turn each `/` into `\` — src/system/link_target_path_tests.rs::link_target_path_turns_the_link_bytes_into_its_path [slashes]
- On Windows, refuse a non-UTF-8 target with `InvalidData` — src/system/link_target_path_tests.rs::link_target_path_turns_the_link_bytes_into_its_path [non-UTF-8]

## ContinueLine

- Compare equal when both lists are equal — src/join/continue_line_tests.rs::continue_line_construction_and_equality
- Compare unequal when only not_replayed differs — src/join/continue_line_tests.rs::continue_line_construction_and_equality
- Compare unequal when only replay differs — src/join/continue_line_tests.rs::continue_line_construction_and_equality
- Compare unequal when an id moves from replay to not_replayed — src/join/continue_line_tests.rs::continue_line_construction_and_equality
- Compare unequal when the order differs — src/join/continue_line_tests.rs::continue_line_construction_and_equality

## Display for JoinError

- Display Git arguments, exit code and stderr — src/join/join_error_display_tests.rs::git_shows_args_code_and_stderr
- Name missing onto and explain why attributes cannot be read — src/join/join_error_display_tests.rs::onto_missing_says_attributes_cannot_be_read
- Name the missing tip ref — src/join/join_error_display_tests.rs::tip_missing_names_the_tip["refs/heads/topic"]
- Name the missing tip by object ID — src/join/join_error_display_tests.rs::tip_missing_names_the_tip[ID]
- Name the merge commit and require one parent — src/join/join_error_display_tests.rs::merge_commit_says_one_parent_only
- Name the root commit and require one parent — src/join/join_error_display_tests.rs::root_commit_says_one_parent_only
- Name the tip ref omitted from replay updates — src/join/join_error_display_tests.rs::tip_not_replayed_names_the_ref
- Identify the commit and explain the empty author date refusal — src/join/join_error_display_tests.rs::empty_author_date_names_the_commit_and_says_why
- Name the paused commit by its short id and say its resolution is not replayed — src/join/join_error_display_tests.rs::paused_off_line_names_the_short_id_and_says_not_replayed

## From<GitError> for JoinError

- Wrap the original Git error unchanged in Git — src/join/join_error_from_git_tests.rs::git_error_becomes_the_git_variant_unchanged

## Display for JoinRunError

- Include the replay refusal and say no ref moved — src/join/join_run_error_display_tests.rs::replay_carries_the_replay_refusal_and_says_join_moved_no_ref
- Name the operation log and refused ref — src/join/join_run_error_display_tests.rs::oplog_names_the_op_log_and_the_refused_ref
- Display Git arguments, status and stderr — src/join/join_run_error_display_tests.rs::git_shows_args_code_and_stderr
- Name the missing zone ref and explain join does not create it — src/join/join_run_error_display_tests.rs::zone_missing_names_the_zone_ref_and_that_join_does_not_create_it
- Name the missing request ref — src/join/join_run_error_display_tests.rs::request_missing_names_the_request_ref
- Name both unrelated refs and say neither moved — src/join/join_run_error_display_tests.rs::unrelated_names_both_refs_and_says_join_moved_no_ref
- Name the failed operation and key and say no ref moved — src/join/join_run_error_display_tests.rs::op_failed_names_the_op_and_its_key_and_says_join_moved_no_ref
- Name the repeated key and say no ref moved — src/join/join_run_error_display_tests.rs::op_repeated_names_the_key_and_says_join_moved_no_ref
- Identify the non-UTF-8 path — src/join/join_run_error_display_tests.rs::state_path_names_the_path_and_says_it_is_not_utf8
- Give the state write path and I/O error — src/join/join_run_error_display_tests.rs::state_write_names_the_path_and_the_io_error
- Name the absent state file — src/join/join_run_error_display_tests.rs::nothing_to_resolve_names_the_state_path
- List each marked file and line number — src/join/join_run_error_display_tests.rs::still_marked_names_each_file_and_its_lines
- Show the stale ref, expected and actual tips, kept state and recovery step — src/join/join_run_error_display_tests.rs::state_stale_names_the_ref_both_tips_the_kept_file_and_the_way_out
- Explain when the stale ref no longer exists — src/join/join_run_error_display_tests.rs::state_stale_with_the_ref_gone_says_it_does_not_exist
- Show the state read path and I/O error — src/join/join_run_error_display_tests.rs::state_read_names_the_path_and_the_io_error
- Name the corrupt state file and reason — src/join/join_run_error_display_tests.rs::state_corrupt_names_the_path_and_the_reason
- Explain that the ref moved and cleanup requires another resolve — src/join/join_run_error_display_tests.rs::state_remove_names_the_path_and_says_the_ref_moved_and_to_resolve_again
- Name the unreadable conflict file and I/O error — src/join/join_run_error_display_tests.rs::file_read_names_the_path_and_the_io_error
- Name the conflicting folder and how to proceed — src/join/join_run_error_display_tests.rs::conflicted_path_is_folder_names_the_path_and_the_way_out
- Name the refused path and Git’s reason — src/join/join_run_error_display_tests.rs::conflicted_path_refused_names_the_path_and_gits_reason
- Report refusal without inventing a path — src/join/join_run_error_display_tests.rs::conflicted_path_refused_without_a_path_says_the_paths_were_refused
- Name the operation and suggest plain undo or checking its ID — src/join/join_run_error_display_restore_tests.rs::not_a_resolve_op_names_the_op_and_says_to_undo_it_plainly_or_check_the_id
- Name the operation and corruption reason without suggesting a next step — src/join/join_run_error_display_restore_tests.rs::recorded_state_corrupt_names_the_op_and_the_reason_and_no_next_step
- Show the ref and both tips and direct undo first — src/join/join_run_error_display_restore_tests.rs::restore_stale_names_the_ref_both_tips_and_to_undo_the_move_first
- Identify a missing restore ref — src/join/join_run_error_display_restore_tests.rs::restore_stale_with_the_ref_gone_says_it_does_not_exist
- Name the preserved state file and both ways forward — src/join/join_run_error_display_restore_tests.rs::state_present_names_the_kept_file_and_the_two_ways_on

## onto_found

- Pass an onto the git found, whatever id it found — src/join/onto_found_tests.rs::onto_found_passes_a_found_onto_and_refuses_a_missing_one_naming_it
- Refuse an onto the git lacks with OntoMissing naming it — src/join/onto_found_tests.rs::onto_found_passes_a_found_onto_and_refuses_a_missing_one_naming_it

## tip_found

- Answer the id the git found for the tip — src/join/tip_found_tests.rs::tip_found_answers_the_found_id_and_refuses_a_missing_tip_naming_it
- Refuse a tip the git lacks with TipMissing naming it as given, a ref or an id — src/join/tip_found_tests.rs::tip_found_answers_the_found_id_and_refuses_a_missing_tip_naming_it

## decide_group_run_end

- Keep stderr even for exit zero — src/snapshot/decide_group_run_end_tests.rs::exit_zero_keeps_its_stderr
- Keep both nonzero code and stderr — src/snapshot/decide_group_run_end_tests.rs::a_non_zero_exit_keeps_its_code_and_stderr
- Report signal exit without a code — src/snapshot/decide_group_run_end_tests.rs::killed_by_a_signal_is_exited_with_no_code
- Truncate overlong exit stderr to 4096 bytes — src/snapshot/decide_group_run_end_tests.rs::stderr_is_cut_to_4096_bytes
- Keep exactly 4096 bytes intact — src/snapshot/decide_group_run_end_tests.rs::stderr_at_4096_bytes_is_kept_whole
- Include the I/O cause in SpawnFailed — src/snapshot/decide_group_run_end_tests.rs::a_spawn_error_is_spawn_failed_with_its_text
- Replace invalid UTF-8 in exit stderr — src/snapshot/decide_group_run_end_tests.rs::invalid_utf8_in_stderr_is_replaced
- Include elapsed limit and captured stderr on timeout — src/snapshot/decide_group_run_end_tests.rs::a_timed_out_run_is_timed_out_with_its_limit_and_stderr
- Use empty text for a silent timeout — src/snapshot/decide_group_run_end_tests.rs::a_timed_out_run_with_no_stderr_is_timed_out_with_empty_stderr
- Cap timeout stderr at 4096 bytes — src/snapshot/decide_group_run_end_tests.rs::a_timed_out_runs_stderr_is_cut_to_4096_bytes
- Replace invalid UTF-8 in timeout stderr — src/snapshot/decide_group_run_end_tests.rs::invalid_utf8_in_a_timed_out_runs_stderr_is_replaced

## outside_path

- Reject a rooted path — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("/abs/x", Some("Absolute"))]
- Prefer Absolute to ParentPart on a rooted path — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("/a/../b", Some("Absolute"))]
- Reject a leading parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("../x", Some("ParentPart"))]
- Reject an interior parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("a/../b", Some("ParentPart"))]
- Reject a trailing parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("a/..", Some("ParentPart"))]
- Reject a lone parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("..", Some("ParentPart"))]
- Pass a relative file through the outside check — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("a", None)]
- Pass a nested file through the outside check — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("a/b/c.txt", None)]
- Allow a leading current-directory component through the outside check — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("./a", None)]
- Do not mistake embedded dots for a parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("a..b/..c", None)]
- Do not treat three dots as a parent — src/snapshot/outside_path_tests.rs::outside_path_refuses_a_root_or_a_parent_part_and_passes_the_rest[("...", None)]

## hooked_refusal_text

- Omit pre-commit output while naming exit 1 — src/snapshot/hooked_refusal_text_tests.rs::hooked_refusal_text_names_the_hook_and_its_exit_code_and_leaves_out_its_output[("pre-commit", 1, "the pre-commit hook refused the commit with exit code 1")]
- Name commit-msg and exit 3 without its output — src/snapshot/hooked_refusal_text_tests.rs::hooked_refusal_text_names_the_hook_and_its_exit_code_and_leaves_out_its_output[("commit-msg", 3, "the commit-msg hook refused the commit with exit code 3")]
- Preserve signal-derived exit 137 without output — src/snapshot/hooked_refusal_text_tests.rs::hooked_refusal_text_names_the_hook_and_its_exit_code_and_leaves_out_its_output[("pre-commit", 137, "the pre-commit hook refused the commit with exit code 137")]

## Display for CommitPathsError

- Name the absolute path and no writes — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[ CommitPathsError::Absolute { path: path("/w/x") }]
- Name the path containing a parent and no writes — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::ParentPart { path: path("../x") }]
- Name path and symlink and no writes — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::ThroughSymlink { path: path("link/x"), link: path("link") }]
- Name the path, inspection cause and no writes — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::Ancestor { path: path("a/b/c"), error: Error::new(ErrorKind::PermissionDenied, "denied") }]
- Name the ignored file and no commit — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::NotAdded { path: path("ignored.txt") }]
- Include the path refusal and no commit — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::Paths(TreeWithPathsRefusal::FolderInFrom { path: path("src") })]
- Include Git command, status and reason and no commit — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::Git(git)]
- Name the written commit, index cause and retained refs, files and possible index states — src/snapshot/commit_paths_error_display_tests.rs::commit_paths_error_shows_one_sentence_per_variant[CommitPathsError::IndexNotSet { commit, error: IndexTreeError::Unmerged { paths: vec![path("a.txt")] } }]

## Display for CommitPathsFailure

- Name the refusing hook and code but not output and report no commit — src/snapshot/commit_paths_failure_display_tests.rs::commit_paths_failure_shows_one_sentence_per_variant[ CommitPathsFailure::HookRefused(HookedCommitRefusal { hook: "pre-commit", code: 1, output: "lint: out\nlint: err\n".into(), })]
- Display the underlying path error unchanged — src/snapshot/commit_paths_failure_display_tests.rs::commit_paths_failure_shows_one_sentence_per_variant[CommitPathsFailure::Paths(CommitPathsError::NotAdded { path: PathBuf::from("ignored.txt") })]

## From<CommitPathsError> for CommitPathsFailure

- Wrap a CommitPathsError in Paths without losing its payload — src/snapshot/commit_paths_failure_from_tests.rs::a_commit_paths_error_becomes_paths_with_the_same_error

## remote_intent_verdict

- Answer None when no record has the key — src/op/remote_intent_verdict_tests.rs::remote_intent_verdict_cases
- Answer AlreadyOpen with the last open remote intent for the key — src/op/remote_intent_verdict_tests.rs::remote_intent_verdict_cases
- Answer Repeated with the done record for the key, even over an open remote intent — src/op/remote_intent_verdict_tests.rs::remote_intent_verdict_cases
- Answer None for an unmarked intent or a failed record with the key — src/op/remote_intent_verdict_tests.rs::remote_intent_verdict_cases

## close_intent_record

- Done keeps the intent's identity, moves, values and remote mark, stamps the time given and answers Moved — src/op/close_intent_record_tests.rs::close_intent_record_cases
- Failed keeps the same and answers NotMoved naming the refs given, absences included — src/op/close_intent_record_tests.rs::close_intent_record_cases
- Refuse an id with no open intent with NotOpen naming it — src/op/close_intent_record_tests.rs::close_intent_record_cases

## find_done_in

- Give the first done record for the key — src/op/find_done_in_tests.rs::find_done_in_cases
- Give none for an intent alone or a done record of another key — src/op/find_done_in_tests.rs::find_done_in_cases
- Give none for an empty log — src/op/find_done_in_tests.rs::find_done_in_cases
- Give none for a failed record with the key — src/op/find_done_in_tests.rs::find_done_in_cases

## find_local_done_in

- Give the first done record for the key with no remote mark, skipping a remote-marked done ahead of it — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Give none for an intent alone or a done record of another key — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Give none for an empty log — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Give none for a done record only on the remote — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Give none for a local failed record — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Do not match a longer key that starts with the key — src/op/find_local_done_in_tests.rs::find_local_done_in_cases

## find_local_done_moving_in

- Give the newest done record with no remote mark that moves the ref, over an earlier one — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases
- Give none for an empty log — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases
- Give none for a done record moving the ref only on the remote — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases
- Give none for a done record moving another ref — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases
- Do not match a longer refname that starts with the ref — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases
- Give none for a local intent or failed record moving the ref — src/op/find_local_done_moving_in_tests.rs::find_local_done_moving_in_cases

## open_intents_in

- Give the intents with no later done or failed record for their id, in log order — src/op/open_intents_in_tests.rs::open_intents_in_cases

## open_intents

- Empty log has no open intents — src/op/open_intents_tests.rs::open_intents_are_kept_in_log_order
- Return whole intents in order except those with a later done or failed record — src/op/open_intents_tests.rs::open_intents_are_kept_in_log_order

## open_marked_intents

- Empty log has no open marks — src/op/open_marked_intents_tests.rs::open_intents_come_back_in_log_order_remote_ones_included
- Return local and remote intents with values in order, excluding later closures — src/op/open_marked_intents_tests.rs::open_intents_come_back_in_log_order_remote_ones_included

## op_label

- WUJI_OP carries the supplied id unchanged — src/op/op_label_tests.rs::op_label_is_wuji_op_carrying_the_op_id_given["op-123"]
- WUJI_OP carries the supplied id unchanged — src/op/op_label_tests.rs::op_label_is_wuji_op_carrying_the_op_id_given["integration-op-1"]
- WUJI_OP preserves an empty id — src/op/op_label_tests.rs::op_label_is_wuji_op_carrying_the_op_id_given[""]

## close_record

- Preserve identity and moves, setting closing time and done result — src/op/close_record_tests.rs::done_keeps_identity_and_moves[OpPhase::Done]
- Carry failed phase and supplied failure — src/op/close_record_tests.rs::done_keeps_identity_and_moves[OpPhase::Failed]

## wildmatch

- With pathname, `*` and `?` and brackets never match `/`, `**` alone between `/`s or the ends matches zero or more folders, as snapshot's save rule reads it — src/wildmatch_tests.rs::wildmatch_with_pathname
- Without pathname, `*` and `**` cross `/`, `?` and brackets match `/`, as git ls-remote reads `*/<pattern>` against `/<refname>` — src/wildmatch_tests.rs::wildmatch_without_pathname
- `a/**/b` matches `a/b` only with pathname, as git for-each-ref matches it and git ls-remote does not (double_star_shortcut_needs_pathname) — src/wildmatch_tests.rs::wildmatch_with_pathname, src/wildmatch_tests.rs::wildmatch_without_pathname
- `a**b` matches `a/b` only without pathname, as git ls-remote matches it and git for-each-ref does not (inner_double_star_crosses_slash_without_pathname) — src/wildmatch_tests.rs::wildmatch_with_pathname, src/wildmatch_tests.rs::wildmatch_without_pathname
- POSIX named classes match in both modes — src/wildmatch_tests.rs::wildmatch_with_pathname, src/wildmatch_tests.rs::wildmatch_without_pathname

## MarkedRecord::is_remote_marked

- True when the record carries a remote mark, even an empty one; false when it carries none — src/op/marked_record_is_remote_marked_tests.rs::is_remote_marked_only_with_a_remote

## open_unremoted_intents

- Give the open intents whose remote mark is none, with their values, in log order — src/op/open_unremoted_intents_tests.rs::open_unremoted_intents_leave_out_remote_marks
- Empty log gives none — src/op/open_unremoted_intents_tests.rs::open_unremoted_intents_leave_out_remote_marks

## recorded_base

- Read both bases on a completed rebase — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["join-rebase, done"]
- Read both bases on a combined move — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["join-zone-request, done"]
- Read bases even on rebase intent — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["join-rebase, intent"]
- Read bases even on a failed combined move — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["join-zone-request, failed"]
- Find bases after the resolve values — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["a resolve's final op, the bases after folder_tree and join_state"]
- Take the first occurrence of each key — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["the first of repeated values taken"]
- Return NotRecorded without values — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["no values"]
- Return NotRecorded for a resolve with no bases — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["an older resolve op with only folder_tree and join_state"]
- Return NotRecorded without base_after — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["only base_before"]
- Return NotRecorded without base_before — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["only base_after"]
- Ignore other operation kinds even with both values — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["another kind carrying both"]
- Prefix an unreadable prior base reason with base_before — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["a garbled base_before"]
- Prefix an unreadable new base reason with base_after — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["a garbled base_after"]
- Accept a plain base — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["no partners"]
- Preserve partner order and decode escaped names — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["two partners in order, a zone name escaped"]
- Read a request between zone and tip — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a request partner between zone and tip"]
- Reject empty text — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["empty text"]
- Reject truncated JSON — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["cut short"]
- Reject invalid JSON with its byte offset — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["not JSON"]
- Reject a top-level array — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["an array"]
- Reject missing partners — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["partners missing"]
- Reject a missing base — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["base missing"]
- Reject extra members — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["an extra member"]
- Reject partners before base — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["members reordered"]
- Reject an invalid base ID — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a bad base id"]
- Reject a numeric base — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a base that is a number"]
- Reject non-array partners — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["partners not an array"]
- Reject a missing partner tip — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a partner missing its tip"]
- Reject reordered fields in the second partner — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a second partner reordered"]
- Reject an invalid partner tip — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a bad partner tip"]
- Reject a non-string zone — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a zone that is not a string"]
- Reject a request after the tip — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a request after the tip"]
- Reject a non-string request — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else["a request that is not a string"]
- Read the written layout of a partnerless base into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else[RequestBase { base: oid(TWO), partners: vec![] }]
- Read the written layout of a long base ID into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else[RequestBase { base: oid(LONG), partners: vec![partner("join", ONE)] }]
- Read the written layout of control bytes and Unicode in names into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else[RequestBase { base: oid(ONE), partners: vec![partner("a\nb\u{1}\"", TWO), partner("ünï", LONG)] }]
- Read the written layout of empty and repeated zone names into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else[RequestBase { base: oid(THREE), partners: vec![partner("", ONE), partner("x", ONE), partner("x", TWO)] }]
- Read the written layout of an escaped request beside a zone partner into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else[RequestBase { base: oid(ONE), partners: vec![request_partner("a", "r\"\n", TWO), partner("a", THREE)] }]
- Read the written layout of empty and Unicode requests into its RequestBase — src/join/decode_request_base_tests.rs::decode_request_base_reads_the_layout_and_refuses_anything_else
- Report base_before first when both values are unreadable — src/join/recorded_base_tests.rs::recorded_base_reads_the_two_values_of_a_join_op["both bases garbled"]

## tree_refusal

- Name the folder in the source tree — src/join/tree_refusal_tests.rs::a_folder_refusal_is_conflicted_path_is_folder_naming_its_path[TreeWithPathsRefusal::FolderInFrom { path: p("src/a.rs") }]
- Name the folder in the base tree — src/join/tree_refusal_tests.rs::a_folder_refusal_is_conflicted_path_is_folder_naming_its_path[TreeWithPathsRefusal::FolderInBase { path: p("lib") }]
- Preserve spaces and quotes in the folder path — src/join/tree_refusal_tests.rs::a_folder_refusal_is_conflicted_path_is_folder_naming_its_path[TreeWithPathsRefusal::FolderInFrom { path: p("my \"odd\" file.txt") }]
- Report the first overlap path in input order with the refusal reason — src/join/tree_refusal_tests.rs::a_path_refusal_or_unreadable_answer_is_conflicted_path_refused[TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Overlap { folder: p("lib"), inner: p("lib/x") })]
- Name no path when neither overlap path is present — src/join/tree_refusal_tests.rs::a_path_refusal_or_unreadable_answer_is_conflicted_path_refused[TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Overlap { folder: p("doc"), inner: p("doc/y") })]
- Keep the original path and reason for a non-stored spelling — src/join/tree_refusal_tests.rs::a_path_refusal_or_unreadable_answer_is_conflicted_path_refused[TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::NotAsStored { path: p("/abs") })]
- Name even an empty unusable path — src/join/tree_refusal_tests.rs::a_path_refusal_or_unreadable_answer_is_conflicted_path_refused[TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Unusable { path: p("") })]
- Keep an unreadable answer’s message without naming a path — src/join/tree_refusal_tests.rs::a_path_refusal_or_unreadable_answer_is_conflicted_path_refused[TreeWithPathsAnswerError::Unreadable { message: "write-tree answered no tree id".to_string() }]
- Preserve Git arguments, status and stderr — src/join/tree_refusal_tests.rs::every_git_failure_passes_through_equal_even_with_no_code_and_no_args
- Keep a missing exit code unchanged — src/join/tree_refusal_tests.rs::every_git_failure_passes_through_equal_even_with_no_code_and_no_args
- Keep a failure with neither arguments nor status — src/join/tree_refusal_tests.rs::every_git_failure_passes_through_equal_even_with_no_code_and_no_args

## JoinAnswer::fmt

- Name the joined request tip and zone and say nothing moved — src/join/join_answer_display_tests.rs::joined_names_the_tip_and_zone_and_says_nothing_moved
- Show the fast-forwarded zone ref and both tips — src/join/join_answer_display_tests.rs::fast_forwarded_names_the_zone_ref_and_both_ids
- Show the rebased request ref and tips as the move only, with no next step and no test advice — src/join/join_answer_display_tests.rs::rebased_names_the_request_ref_ids_and_the_move
- Do not imply the zone moved on rebase — src/join/join_answer_display_tests.rs::rebased_says_nothing_about_the_zone_moving
- Omit the folder tree on a plain rebase — src/join/join_answer_display_tests.rs::rebased_from_a_plain_join_is_the_whole_text_with_no_folder_tree
- Show the tree to move from after resolve — src/join/join_answer_display_tests.rs::rebased_from_a_resolve_names_the_folder_tree_to_move_from
- Show the conflicted commit, state path, each file on its own line and the resolve command — src/join/join_answer_display_tests.rs::conflicted_names_commit_state_each_file_on_its_own_line_and_resolve
- Show the source commit, written files and next edit and resolve step — src/join/join_answer_display_tests.rs::files_written_names_the_commit_each_file_and_the_next_step
- List skipped paths separately — src/join/join_answer_display_tests.rs::files_written_lists_the_skipped_paths_under_their_own_line
- List submodules with checkout instructions — src/join/join_answer_display_tests.rs::files_written_lists_the_submodules_with_their_step
- List skipped paths before submodules — src/join/join_answer_display_tests.rs::files_written_lists_the_skipped_paths_then_the_submodules
- Leave the not-replayed commits out of the Rebased text — src/join/join_answer_display_tests.rs::rebased_from_a_resolve_names_the_folder_tree_to_move_from
- Leave the not-replayed commits out of the Conflicted text — src/join/join_answer_display_tests.rs::conflicted_names_commit_state_each_file_on_its_own_line_and_resolve

## BaseJoinAnswer

- NothingToJoin equals another carrying the same base — src/join/base_join_answer_tests.rs::nothing_to_join_carries_its_base["the same base"]
- NothingToJoin differs when the base commit differs — src/join/base_join_answer_tests.rs::nothing_to_join_carries_its_base["another base commit"]
- NothingToJoin differs when the partners differ — src/join/base_join_answer_tests.rs::nothing_to_join_carries_its_base["other partners"]
- NothingToJoin differs from PartnersConflicted — src/join/base_join_answer_tests.rs::nothing_to_join_carries_its_base["partners conflicted"]

## JOIN_STATE

- Name the recorded pause join_state — src/join/join_state_name_tests.rs::the_name_is_join_state

## DEFAULT_SIZE_CAP

- Is 5,242,880 bytes — src/snapshot/default_size_cap_tests.rs::default_size_cap_is_5_242_880_bytes

## BUILT_IN_FOLDERS

- Is target, node_modules and .build, in that order — src/snapshot/built_in_folders_tests.rs::built_in_folders_are_target_node_modules_and_build_in_order

## snapshot_ref_name

- Without an attempt use refs/wuji/snap/<zone>/<request> — src/snapshot/snapshot_ref_name_tests.rs::names_the_zone_and_request_ref
- Use refs/wuji/trysnap/<zone>/<request>/<attempt> for a positive attempt — src/snapshot/snapshot_ref_name_tests.rs::names_the_attempt_trysnap_ref
- Write u32::MAX as 4294967295 — src/snapshot/snapshot_ref_name_tests.rs::names_the_largest_attempt_in_decimal
- Return BadTarget naming an empty zone — src/snapshot/snapshot_ref_name_tests.rs::refuses_an_empty_zone_naming_it
- Name the zone and its slash-containing value — src/snapshot/snapshot_ref_name_tests.rs::refuses_a_zone_with_a_slash_naming_it_and_its_text
- Return BadTarget naming an empty request — src/snapshot/snapshot_ref_name_tests.rs::refuses_an_empty_request_naming_it
- Name the request and its slash-containing value — src/snapshot/snapshot_ref_name_tests.rs::refuses_a_request_with_a_slash_naming_it_and_its_text
- Reject an empty attempt zone — src/snapshot/snapshot_ref_name_tests.rs::refuses_an_empty_zone_with_an_attempt_naming_it
- Reject a slash in an attempt zone and include its value — src/snapshot/snapshot_ref_name_tests.rs::refuses_a_zone_with_a_slash_with_an_attempt_naming_it_and_its_text
- Reject an empty attempt request — src/snapshot/snapshot_ref_name_tests.rs::refuses_an_empty_request_with_an_attempt_naming_it
- Reject a slash in an attempt request and include its value — src/snapshot/snapshot_ref_name_tests.rs::refuses_a_request_with_a_slash_with_an_attempt_naming_it_and_its_text
- Reject attempt zero by name and value — src/snapshot/snapshot_ref_name_tests.rs::refuses_attempt_zero_naming_it_and_its_value
- For a Checkout, checked for shape only, use refs/wuji/checkout-snap/<branch without refs/heads/> — src/snapshot/snapshot_ref_name_tests.rs::names_a_checkout_ref_from_its_branch
- Keep the slashes of a Checkout branch's name — src/snapshot/snapshot_ref_name_tests.rs::names_a_checkout_ref_whose_branch_holds_a_slash
- Return BadTarget naming an empty Checkout branch — src/snapshot/snapshot_ref_name_tests.rs::refuses_an_empty_checkout_branch_naming_it
- Return BadTarget naming a Checkout branch not under refs/heads/ and its value — src/snapshot/snapshot_ref_name_tests.rs::refuses_a_checkout_branch_without_refs_heads_naming_it_and_its_text
- Return BadTarget naming the Checkout branch when it is refs/heads/ alone — src/snapshot/snapshot_ref_name_tests.rs::refuses_refs_heads_alone_naming_the_branch

## left_out_by_folder

- Keep a top-level file out of the result — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[a top-level file is not left out]
- List paths below target, node_modules and .build at any depth — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[nested under each built-in name]
- Do not count the final file name as a folder — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[a file named target is not under a folder]
- Match a caller-supplied folder — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[an extra folder]
- Do not assume an extra name when none was supplied — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[without the extra folder]
- Match a nested run of multiple components — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[a multi-part extra folder]
- Reject a run interrupted by another component — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[a multi-part name's parts must be contiguous]
- Ignore empty names — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[an empty name matches nothing]
- Return a repeated path once — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[each path once]
- Preserve input order across built-in and extra matches — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[order kept]
- Ignore empty components within slash-separated extra names — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[empty parts inside a name are dropped]
- Do not match a mere prefix of a folder component — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[a name is not a prefix of a part]
- Return an empty list for empty input — src/snapshot/left_out_by_folder_tests.rs::left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once[no paths]

## sentence_refusal

- Reject empty text as empty — src/snapshot/sentence_refusal_tests.rs::empty_sentence_is_refused_as_empty
- Reject whitespace alone as empty — src/snapshot/sentence_refusal_tests.rs::whitespace_only_sentence_is_refused_as_empty
- Reject embedded LF as a line break — src/snapshot/sentence_refusal_tests.rs::newline_inside_is_refused_as_line_break
- Reject embedded CR as a line break — src/snapshot/sentence_refusal_tests.rs::carriage_return_inside_is_refused_as_line_break
- Reject embedded CRLF as a line break — src/snapshot/sentence_refusal_tests.rs::crlf_inside_is_refused_as_line_break
- Treat a lone newline as empty before checking line breaks — src/snapshot/sentence_refusal_tests.rs::lone_newline_is_refused_as_empty_because_empty_is_checked_first
- Accept a nonblank single line — src/snapshot/sentence_refusal_tests.rs::plain_sentence_is_accepted
- Allow surrounding spaces — src/snapshot/sentence_refusal_tests.rs::surrounding_spaces_are_accepted
- Allow internal tabs — src/snapshot/sentence_refusal_tests.rs::tab_inside_is_accepted

## refused_paths

- Allow an addition below an allowed root — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &[], &[]), "src/a", SavedChange::Added, None)]
- Refuse an addition outside all allowed roots — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &[], &[]), "root-new", SavedChange::Added, Some(OUTSIDE))]
- Match components rather than text prefixes on modifications — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &[], &[]), "srcx/f", SavedChange::Modified, Some(OUTSIDE))]
- Apply the outside check even to deletions — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &[], &[]), "old", SavedChange::Deleted, Some(OUTSIDE))]
- Skip the outside check with no allowed roots — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[], &[]), "new-root", SavedChange::Added, None)]
- Name the matching pattern for a root addition — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[], &env), ".env", SavedChange::Added, Some("matches **/.env"))]
- Name the matching pattern for a nested modification — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[], &env), "src/.env.local", SavedChange::Modified, Some("matches **/.env.*"))]
- Honor a later pattern exception — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[], &env), "src/.env.example", SavedChange::Added, None)]
- Skip the pattern check for deletions — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[], &["**/*.pem"]), "src/k.pem", SavedChange::Deleted, None)]
- Give the outside reason before a pattern reason — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &[], &env), "x/.env", SavedChange::Added, Some(OUTSIDE))]
- Naming another file does not exempt descendants of a named folder — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["srcx", ".env"], &env), "srcx/.env.local", SavedChange::Added, Some("matches **/.env.*"))]
- Naming dot bypasses the outside check — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["."], &[]), "root-new", SavedChange::Added, None)]
- Naming dot does not bypass patterns — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &["."], &env), ".env", SavedChange::Added, Some("matches **/.env"))]
- Normalize a leading dot before checking descendants — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &["./src"], &env), "src/.env", SavedChange::Added, Some("matches **/.env"))]
- An exact root file name overrides a refusal pattern — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &[".env"], &env), ".env", SavedChange::Added, None)]
- An exact nested file name overrides a refusal pattern — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &["src/k.pem"], &["**/*.pem"]), "src/k.pem", SavedChange::Added, None)]
- Accept clean descendants of dot — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &["."], &env), "src/a", SavedChange::Added, None)]
- Allow descendants of a named folder outside allowed roots — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["srcx"], &[]), "srcx/f", SavedChange::Added, None)]
- Allow a matching deletion under a named outside folder — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["srcx"], &env), "srcx/.env", SavedChange::Deleted, None)]
- Ignore a matching path outside the named selection — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["srcx"], &env), "x/.env", SavedChange::Added, None)]
- Check modified descendants at any depth against patterns — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&["src"], &["srcx"], &env), "srcx/a/.env", SavedChange::Modified, Some("matches **/.env"))]
- Return only failing paths with reasons in saved order — src/snapshot/refused_paths_tests.rs::refused_paths_keeps_the_saved_order
- Match an allowed path exactly — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("src", &["src"], true)]
- Match nested components — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("src/a/b", &["src"], true)]
- Reject a shared string prefix — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("srcx/f", &["src"], false)]
- Reject an unrelated file — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("root-file", &["src"], false)]
- Match any allowed root — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("docs/x", &["src", "docs"], true)]
- Do not match an ancestor of an allowed root — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("src", &["src/a"], false)]
- The component check finds no match in an empty root list — src/snapshot/at_or_under_tests.rs::at_or_under_matches_a_root_or_a_path_inside_it[("src/f", &[], false)]
- Return no refusals for an empty change list — src/snapshot/refused_paths_tests.rs::refused_paths_gives_nothing_for_no_changes
- Normalize dot components before granting an exact file exemption — src/snapshot/refused_paths_tests.rs::refused_paths_gives_each_failing_path_with_its_why[(rule(&[], &["./src/k.pem"], &["**/*.pem"]), "src/k.pem", SavedChange::Added, None)]

## refusing_pattern

- Match a root dotfile — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, ".env", Some("**/.env"))]
- Match nested dotfile suffixes — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, "src/.env.local", Some("**/.env.*"))]
- Unrefuse a nested exception — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, "src/.env.example", None)]
- Unrefuse a root exception — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, ".env.sample", None)]
- Match a root extension pattern — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, "k.pem", Some("**/*.pem"))]
- Return None when nothing matches — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&DEFAULT_HEAD, "README.md", None)]
- A later positive match overrides an exception — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&["**/.env.*", "!**/.env.example", "a/**"], "a/.env.example", Some("a/**"))]
- A final negative match cancels a positive match — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&["a/**", "!**/.env.example"], "a/.env.example", None)]
- Return an escaped leading exclamation as written — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&["\\!x"], "!x", Some("\\!x"))]
- Require the literal exclamation when escaped — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&["\\!x"], "x", None)]
- Return None for an empty pattern list — src/snapshot/refusing_pattern_tests.rs::refusing_pattern_gives_the_last_matching_pattern_unless_it_is_negated[(&[], "a/.env", None)]

## SaveError::from

- Wrap a SnapshotError in Snapshot without losing its payload — src/snapshot/save_error_from_tests.rs::a_snapshot_error_becomes_snapshot_with_the_same_error

## SaveError::fmt

- Include hook and code but not output and report no save or branch move — src/snapshot/save_error_display_tests.rs::save_error_shows_one_sentence_per_variant[ SaveError::HookRefused(HookedCommitRefusal { hook: "pre-commit", code: 1, output: "lint: out\nlint: err\n".into(), })]
- List refused paths with reasons in order and report no commit or move — src/snapshot/save_error_display_tests.rs::save_error_shows_one_sentence_per_variant[SaveError::PathsRefused { paths: vec![ RefusedPath { path: PathBuf::from("root-new"), why: "outside the request's paths".into() }, RefusedPath { path: PathBuf::from("src/.env.local"), why: "matches **/.env.*".into() }, ], }]
- Display the snapshot error unchanged — src/snapshot/save_error_display_tests.rs::save_error_shows_one_sentence_per_variant[SaveError::Snapshot(SnapshotError::BadSentence { reason: "it is blank".into() })]

## SnapshotError::fmt

- Keep Git command, status and trimmed stderr — src/snapshot/snapshot_error_display_inner_tests.rs::git_variant_preserves_gitios_command_exit_and_trimmed_stderr_after_snapshot_prefix
- Include the full oplog diagnostic — src/snapshot/snapshot_error_display_inner_tests.rs::oplog_variant_keeps_oplogs_complete_malformed_diagnostic_after_snapshot_prefix
- Identify HEAD missing its ID and state no commit or move — src/snapshot/snapshot_error_display_inner_tests.rs::change_id_missing_formats_the_real_gitio_head_oid_and_exact_no_write_no_move_account
- Preserve nested trailer and Git diagnostics — src/snapshot/snapshot_error_display_inner_tests.rs::trailers_variant_keeps_both_oplog_and_gitio_error_layers_after_snapshot_prefix
- Include invalid ID text and reason — src/snapshot/snapshot_error_display_inner_tests.rs::change_id_variant_keeps_oplogs_quoted_bad_text_and_reason_after_snapshot_prefix
- Name the stale snapshot ref and actual object and report no move — src/snapshot/snapshot_error_display_inner_tests.rs::ref_moved_formats_oplogs_stale_ref_and_actual_gitio_oid_without_losing_the_no_move_account
- Name the stale branch and actual object and report no branch move — src/snapshot/snapshot_error_display_inner_tests.rs::branch_moved_formats_oplogs_stale_ref_and_actual_gitio_oid_with_the_branch_specific_account
- Name the commit, index error and possible index states with files untouched — src/snapshot/snapshot_error_display_inner_tests.rs::index_not_set_formats_commit_oid_and_gitio_error_with_the_exact_preservation_account
- Identify the folder with no HEAD commit — src/snapshot/snapshot_error_display_tests.rs::unborn_head_names_the_folder
- Identify the folder without a branch — src/snapshot/snapshot_error_display_tests.rs::detached_head_names_the_folder
- Give the bad target reason — src/snapshot/snapshot_error_display_tests.rs::bad_target_gives_the_reason
- Give the refused sentence reason — src/snapshot/snapshot_error_display_tests.rs::bad_sentence_gives_the_reason
- Report a stale missing snapshot ref as absent — src/snapshot/snapshot_error_display_tests.rs::ref_moved_with_stale_absent_ref_says_absent
- Name the op when the stale snapshot result is unavailable — src/snapshot/snapshot_error_display_tests.rs::ref_moved_without_a_stale_result_names_the_op
- Report a stale missing branch as absent — src/snapshot/snapshot_error_display_tests.rs::branch_moved_with_stale_absent_ref_says_absent
- Name the op for a non-stale branch result — src/snapshot/snapshot_error_display_tests.rs::branch_moved_with_a_moved_result_names_the_op
- Name the repeated key and op — src/snapshot/snapshot_error_display_tests.rs::op_repeated_names_the_key_and_the_op
- Name the size path and I/O cause — src/snapshot/snapshot_error_display_tests.rs::file_size_names_the_path_and_shows_the_io_error
- Quote the unrepresentable path — src/snapshot/snapshot_error_display_tests.rs::path_not_utf8_quotes_the_path
- Escape invalid path bytes or code units — src/snapshot/snapshot_error_display_tests.rs::path_not_utf8_shows_a_non_utf8_byte_escaped
- List cap mismatches comma-separated — src/snapshot/snapshot_error_display_tests.rs::cap_mismatch_lists_the_paths_comma_separated

## named_roots

- Remove current-directory parts and keep input order — src/snapshot/named_roots_tests.rs::named_roots_removes_curdir_parts_in_input_order

## MergeRules::diagnostics

- Keep returning the lines after the lock is poisoned — src/merge/merge_rules_diagnostics_tests.rs::diagnostics_preserves_lines_after_poisoning

## MergeRules::note

- Append to the shared diagnostics after the lock is poisoned — src/merge/merge_rules_note_tests.rs::note_appends_to_shared_diagnostics_after_poisoning

## attempts_of

- Return attempts in numeric order with full branch names and tips — src/folders/attempts/attempts_of_tests.rs::reads_attempts_sorted_by_k_with_their_folders
- Attach the matching worktree path or None for a folderless branch — src/folders/attempts/attempts_of_tests.rs::reads_attempts_sorted_by_k_with_their_folders
- Accept attempt number 4294967295 — src/folders/attempts/attempts_of_tests.rs::reads_the_largest_attempt_number
- Ignore zero and numbers above 4294967295 — src/folders/attempts/attempts_of_tests.rs::ignores_odd_attempt_numbers
- Ignore empty, signed, zero-padded, nonnumeric or nested number tails — src/folders/attempts/attempts_of_tests.rs::ignores_odd_attempt_numbers
- Ignore other zones, other requests, shared prefixes and non-try refs — src/folders/attempts/attempts_of_tests.rs::ignores_other_requests_zones_and_shared_prefixes
- Read canonical decimal attempt numbers from 1 through 4294967295 — src/folders/attempts/attempt_number_tests.rs::canonical_decimals_are_read
- Ignore an empty attempt number — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none[""]
- Ignore attempt zero — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none["0"]
- Ignore numbers with leading zeros — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none["01"]
- Ignore signed numbers — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none["+1"]
- Ignore numbers padded with whitespace — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none[" 1"]
- Ignore numbers above u32::MAX — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none["4294967296"]
- Ignore nonnumeric suffixes — src/folders/attempts/attempt_number_tests.rs::every_other_spelling_is_none["x"]

## CheckoutRecord

- Hold the branch, parent, base, paths and actor it was made with, through a clone — src/folders/checkout_record_tests.rs::checkout_record_holds_branch_parent_base_paths_and_actor
- Compare equal only when branch, parent, base, paths and actor all match — src/folders/checkout_record_tests.rs::checkout_record_is_equal_only_when_every_field_is

## ContentOn

- Parent differs from Zone and Origin — src/folders/content_on_tests.rs::content_on_parent_differs_from_zone_and_origin

## ListedRecord

- Hold a folder record or a checkout record with every field it was made with — src/folders/listed_record_tests.rs::listed_record_holds_a_folder_or_a_checkout_record, src/folders/checkout_record_tests.rs::checkout_record_holds_branch_parent_base_paths_and_actor
- Compare equal only when the variant and the record both match — src/folders/listed_record_tests.rs::listed_record_is_equal_only_when_variant_and_record_match
- Be the record of both FolderDisk and SkippedFolder, for a folder and for a checkout — src/folders/listed_record_tests.rs::folder_disk_and_skipped_folder_hold_a_listed_record

## Display for FolderError

- Display Plan as the underlying plan refusal — src/folders/error/folder_error_display_tests.rs::plan_reads_as_the_plan_refusal
- Prefix a record decoding error with the record file path — src/folders/error/folder_error_display_tests.rs::record_names_the_file_and_the_reason
- Show the Git command, exit code and diagnostic — src/folders/error/folder_error_display_tests.rs::git_reads_as_the_git_error
- Display Oplog as the underlying log error — src/folders/error/folder_error_display_tests.rs::oplog_reads_as_the_oplog_error
- Identify the folders lock with the lock error — src/folders/error/folder_error_display_tests.rs::lock_names_the_folders_lock
- Say the folder was not made before the free-space refusal — src/folders/error/folder_error_display_tests.rs::below_floor_says_the_folder_was_not_made
- Name the disk probe path and failure reason — src/folders/error/folder_error_display_tests.rs::disk_probe_names_the_path_and_reason
- Describe a zone record by its zone — src/folders/error/folder_text_tests.rs::zone_record_reads_as_the_zone_folder
- Describe a request record by zone and request — src/folders/error/folder_text_tests.rs::request_record_with_a_request_names_it
- Describe a nameless request as a request folder for its zone — src/folders/error/folder_text_tests.rs::request_record_with_no_request_reads_as_a_request_folder
- Describe a named attempt by number, zone and request — src/folders/error/folder_text_tests.rs::attempt_record_with_a_request_names_attempt_and_request
- Describe an attempt without a request by number and zone — src/folders/error/folder_text_tests.rs::attempt_record_with_no_request_names_the_attempt
- For an occupied zone path identify the zone and suggest removal or another path — src/folders/error/folder_error_display_tests.rs::different_folder_names_a_zone_folder
- For an occupied request path identify the request and suggest removal or another path — src/folders/error/folder_error_display_tests.rs::different_folder_names_a_request_folder
- For an occupied attempt path name its number and request and offer another path — src/folders/error/folder_error_display_tests.rs::different_folder_names_an_attempt_folder_and_its_request
- For an occupied attempt path without a request give the number and zone and offer another path — src/folders/error/folder_error_display_tests.rs::different_folder_names_an_attempt_folder_with_no_request
- Name the non-Wuji path and the reason — src/folders/error/folder_error_display_tests.rs::not_a_folder_names_the_path_and_reason
- Name the folder removed before checkout and say nothing changed — src/folders/error/folder_error_display_tests.rs::removed_meanwhile_names_the_removed_folder
- Name the checked-out branch and holding worktree — src/folders/error/folder_error_display_tests.rs::branch_checked_out_names_branch_and_holder
- Name the existing branch and explain why the folder was not made — src/folders/error/folder_error_display_tests.rs::branch_exists_names_the_branch
- Name the missing zone branch — src/folders/error/folder_error_display_tests.rs::zone_branch_missing_names_the_branch
- Name the missing parent branch as typed — src/folders/error/folder_error_display_tests.rs::parent_missing_names_the_parent_branch
- Name the checkout's path and say a checkout has no zone, request or attempt — src/folders/error/folder_error_display_tests.rs::checkout_folder_names_the_path_and_the_kind
- Name the missing request branch and advise making its folder first — src/folders/error/folder_error_display_tests.rs::request_branch_missing_names_the_branch_and_the_next_step
- Name the missing attempt branch and explain what a prior keep leaves — src/folders/error/folder_error_display_tests.rs::attempt_missing_names_the_branch_and_what_keep_leaves
- List every unsaved attempt and say nothing changed — src/folders/error/folder_error_display_tests.rs::attempts_unsaved_names_every_folder_and_nothing_changed
- Name the blocked request and remaining attempts and explain keep, drop and orphan recovery — src/folders/error/folder_error_display_tests.rs::attempts_remain_names_the_folder_every_attempt_and_the_next_step
- Name a single orphan without extra separators — src/folders/error/orphan_error_text_tests.rs::one_folder_is_named_alone
- List orphan attempts and advise repeating keep or drop to restore snapshots — src/folders/error/folder_error_display_tests.rs::orphan_attempt_names_every_folder_and_the_repeat_by_the_harness
- List orphans without snapshots and advise copying work out before manual removal — src/folders/error/folder_error_display_tests.rs::orphan_without_snapshot_names_every_folder_and_removal_by_hand
- Name both branches and explain how to avoid losing newer request commits — src/folders/error/folder_error_display_tests.rs::request_moved_on_names_both_branches_and_the_next_step
- Name the attempt folder and number and direct removal to keep — src/folders/error/folder_error_display_tests.rs::attempt_folder_names_the_folder_and_its_number
- Name the unsaved folder and direct the caller to save before moving — src/folders/error/folder_error_display_tests.rs::not_saved_names_the_folder_and_the_next_step
- List the unmoved folder and every obstructing path — src/folders/error/folder_error_display_tests.rs::move_refused_names_the_folder_and_every_path_in_the_way
- Name the branch, actual commit and both expected move tips — src/folders/error/folder_error_display_tests.rs::branch_elsewhere_names_where_the_branch_is_and_both_tips
- Show no commit for an absent branch alongside both move tips — src/folders/error/folder_error_display_tests.rs::branch_elsewhere_with_no_commit_says_so
- With no refused files advise saving before repeating removal — src/folders/error/not_removed_unsaved_text_tests.rs::not_removed_unsaved_with_no_refused_file_says_save
- List files refused by the snapshot cap and its byte limit — src/folders/error/not_removed_unsaved_text_tests.rs::not_removed_unsaved_names_the_refused_files_and_the_cap
- Omit an unknown byte limit while naming refused files — src/folders/error/not_removed_unsaved_text_tests.rs::not_removed_unsaved_with_no_cap_leaves_the_cap_out
- Name both unjoined branches and advise joining before removal — src/folders/error/not_joined_text_tests.rs::not_joined_names_both_branches_and_the_next_step
- Name a checkout's branch, its path and its parent and say its changes are not on the parent — src/folders/error/folder_error_display_tests.rs::not_on_parent_names_the_branch_the_path_and_the_parent
- Name a partly removed folder's path and every entry git left, comma-joined — src/folders/error/partly_removed_text_tests.rs::partly_removed_names_the_path_and_every_entry_left
- With nothing listed as left, say what git left there could not be listed — src/folders/error/partly_removed_text_tests.rs::partly_removed_with_nothing_left_says_it_could_not_be_listed
- Identify the zone and explain that removal takes requests only — src/folders/error/folder_error_display_tests.rs::zone_folder_names_the_zone
- Name a moved ref and its commit and advise retrying deletion — src/folders/error/folder_error_display_tests.rs::ref_moved_names_the_ref_and_where_it_is
- Show no commit for a moved ref now absent — src/folders/error/folder_error_display_tests.rs::ref_moved_with_no_commit_says_so
- Name the moved ref, tip and removed attempts and advise retrying with the same saved attempts — src/folders/error/folder_error_display_tests.rs::attempt_refs_left_names_the_ref_where_it_is_and_the_removed_folders
- List all already removed folders in order while keeping every attempt branch — src/folders/error/attempt_refs_left_text_tests.rs::names_the_ref_where_it_is_and_every_removed_folder
- Say when no attempt folder was removed — src/folders/error/attempt_refs_left_text_tests.rs::with_no_folder_removed_says_so
- Show no commit for an absent ref after attempt removal — src/folders/error/attempt_refs_left_text_tests.rs::an_absent_ref_reads_no_commit
- Name the removed folder, moved ref and tip and explain that the branch and snapshot await sweeping — src/folders/error/removed_refs_left_text_tests.rs::removed_refs_left_names_the_folder_both_refs_and_where_the_moved_one_is
- Show no commit for an absent ref after request removal — src/folders/error/removed_refs_left_text_tests.rs::removed_refs_left_with_no_commit_says_so
- Name a forbidden extra ref and its reason and say nothing was swept — src/folders/error/folder_error_display_tests.rs::extra_ref_refused_names_the_ref_and_its_reason
- Identify a protected extra ref and explain the sweep exclusions — src/folders/error/folder_error_display_tests.rs::extra_ref_refused_for_a_protected_ref
- Name the unreachable folder and reason and advise reconnecting its volume before retrying — src/folders/error/folder_error_display_tests.rs::folder_unreachable_names_the_folder_why_and_the_next_step
- Prefix the refusing step's reason with refused by its step — src/folders/error/folder_error_display_tests.rs::step_refused_names_the_step_s_why
- Prefix an I/O failure with its path — src/folders/error/folder_error_display_tests.rs::io_names_the_path_and_the_error

## Error::source for FolderError

- Expose the inner plan refusal — src/folders/error/folder_error_source_tests.rs::plan_source_is_the_plan_error
- Expose the record error with its reason — src/folders/error/folder_error_source_tests.rs::record_source_is_the_record_error
- Expose the Git error with its exit code — src/folders/error/folder_error_source_tests.rs::git_source_is_the_git_error
- Expose the operation log error — src/folders/error/folder_error_source_tests.rs::oplog_source_is_the_oplog_error
- Expose the lock error — src/folders/error/folder_error_source_tests.rs::lock_source_is_the_lock_error
- Expose the below-floor refusal with its free byte count — src/folders/error/folder_error_source_tests.rs::below_floor_source_is_the_below_floor_refusal
- Expose the inner I/O error with its kind — src/folders/error/folder_error_source_tests.rs::io_source_is_the_inner_io_error
- Return no source for folder refusals that wrap no error — src/folders/error/folder_error_source_tests.rs::variants_wrapping_nothing_have_no_source[FolderError::DiskProbe { .. }]
- Return no source for attempt refusals that wrap no error — src/folders/error/folder_error_source_tests.rs::attempt_variants_have_no_source[FolderError::RequestBranchMissing { .. }]

## HeldFolder::reason

- Return SnapshotHoldsWork for the exact snapshot difference message — src/folders/held_folder_reason_tests.rs::reason_reads_the_kind_from_why["its last snapshot holds work its branch lacks"]
- Return Unreadable carrying the original git error text — src/folders/held_folder_reason_tests.rs::reason_reads_the_kind_from_why["git read-tree abc: fatal: failed to unpack tree object abc"]
- An empty reason yields Unreadable with empty text — src/folders/held_folder_reason_tests.rs::reason_reads_the_kind_from_why[""]

## attempt_branch

- Name attempts from 1 as try/<zone>/<request>/<k> in decimal — src/folders/attempts/attempt_branch_tests.rs::names_try_zone_request_k
- Accept attempt 4294967295 — src/folders/attempts/attempt_branch_tests.rs::names_the_largest_attempt_number
- Refuse zero explaining that numbering starts at 1 — src/folders/attempts/attempt_branch_tests.rs::refuses_attempt_zero
- Refuse an invalid zone naming it — src/folders/attempts/attempt_branch_tests.rs::refuses_a_bad_zone
- Refuse a double dot in the request naming it — src/folders/attempts/attempt_branch_tests.rs::refuses_a_bad_request
- Refuse a slash in the request naming the allowed characters — src/folders/attempts/attempt_branch_tests.rs::refuses_a_bad_request

## attempt_path

- Place try-<k> inside the supplied directory — src/folders/attempts/attempt_path_tests.rs::puts_attempt_k_at_try_k
- Keep a relative directory relative — src/folders/attempts/attempt_path_tests.rs::keeps_a_relative_directory_relative

## check_partner

- Accept a zone partner with a good zone name — src/folders/check_partner_tests.rs::check_partner_cases ["web" None]
- Accept a request partner with good zone and request names — src/folders/check_partner_tests.rs::check_partner_cases ["web" Some("fix-1")]
- Refuse a zone partner with a bad zone name, giving zone_branch's reason — src/folders/check_partner_tests.rs::check_partner_cases [".z" None]
- Refuse a request partner with a bad zone name, giving zone_branch's reason — src/folders/check_partner_tests.rs::check_partner_cases [".z" Some("fix-1")]
- Refuse a bad request name, giving request_branch's reason — src/folders/check_partner_tests.rs::check_partner_cases ["web" Some("a..b")]

## request_branch

- Return the short branch name req/<zone>/<request> — src/folders/request_branch_tests.rs::names_req_zone_request
- Refuse an invalid zone naming it — src/folders/request_branch_tests.rs::refuses_a_bad_zone
- Refuse a request containing a double dot naming it — src/folders/request_branch_tests.rs::refuses_a_bad_request
- Refuse an empty request with the request name error — src/folders/request_branch_tests.rs::refuses_a_bad_request
- Distinguish a request name error from a zone name error — src/folders/check_name_tests.rs::refusal_names_what_was_checked

## snap_ref

- Return refs/wuji/snap/<zone>/<request> — src/folders/snap_ref_tests.rs::names_refs_wuji_snap_zone_request
- Refuse an invalid zone naming it — src/folders/snap_ref_tests.rs::refuses_a_bad_zone
- Refuse an invalid request naming it — src/folders/snap_ref_tests.rs::refuses_a_bad_request

## sparse_paths

- Return the sorted unique union of work-order and needed paths — src/folders/sparse_paths_tests.rs::unions_sorts_and_dedupes
- Accept either list alone — src/folders/sparse_paths_tests.rs::either_list_alone_is_enough
- Strip every trailing slash — src/folders/sparse_paths_tests.rs::removes_every_trailing_slash
- Collapse equivalent spellings repeated within and across lists — src/folders/sparse_paths_tests.rs::same_path_in_both_lists_appears_once
- Keep dots inside filenames and directory names — src/folders/sparse_paths_tests.rs::dots_inside_a_name_are_kept
- Keep a carriage return inside a path — src/folders/sparse_paths_tests.rs::keeps_a_carriage_return
- Accept a lone dot for the whole tree — src/folders/sparse_paths_tests.rs::takes_a_lone_dot_as_the_whole_tree[(&["."], &["."])]
- Normalize a dot with trailing slashes to a lone dot — src/folders/sparse_paths_tests.rs::takes_a_lone_dot_as_the_whole_tree[(&["./"], &["."])]
- Keep the whole-tree entry alongside other paths — src/folders/sparse_paths_tests.rs::takes_a_lone_dot_as_the_whole_tree[(&[".", "src"], &[".", "src"])]
- Refuse two empty lists for a request — src/folders/sparse_paths_tests.rs::refuses_an_empty_union
- Refuse an empty path even beside a valid path — src/folders/sparse_paths_tests.rs::refuses_an_empty_path
- Refuse absolute paths including the root slash — src/folders/sparse_paths_tests.rs::refuses_an_absolute_path
- Refuse NUL naming its path — src/folders/sparse_paths_tests.rs::refuses_nul
- Refuse a newline in either list naming the path — src/folders/sparse_paths_tests.rs::refuses_a_line_break_in_either_list
- Refuse a trailing newline in a nested component — src/folders/sparse_paths_tests.rs::refuses_a_line_break_in_a_later_component
- Refuse a parent component — src/folders/sparse_paths_tests.rs::refuses_dot_dotdot_and_empty_components[".."]
- Refuse a dot component inside a longer path — src/folders/sparse_paths_tests.rs::refuses_dot_dotdot_and_empty_components["a/./b"]
- Refuse an empty interior component — src/folders/sparse_paths_tests.rs::refuses_dot_dotdot_and_empty_components["a//b"]
- Name an invalid needed path even when the work-order paths are valid — src/folders/sparse_paths_tests.rs::a_refusal_in_the_needed_list_names_its_path
- Refuse a path that starts with '!' or holds any of * ? [ ] in either list, naming the path, as a git pattern — src/folders/sparse_paths_tests.rs::refuses_a_git_pattern
- Keep a '!' that does not lead the path — src/folders/sparse_paths_tests.rs::keeps_a_bang_inside_a_name

## zone_branch

- Return zone/<zone> keeping the supplied spelling — src/folders/zone_branch_tests.rs::names_zone_slash_zone
- Accept ASCII letters, digits, internal hyphens, underscores and dots — src/folders/check_name_tests.rs::accepts_letters_digits_and_marks["a.b-c_d9"]
- Accept a one-letter zone — src/folders/check_name_tests.rs::accepts_letters_digits_and_marks["x"]
- Accept exactly 100 bytes — src/folders/check_name_tests.rs::accepts_exactly_100_bytes
- Allow lock alone and .lock inside a name rather than at the end — src/folders/check_name_tests.rs::accepts_lock_not_at_end
- Return the name checker's reason for an empty zone or a trailing dot — src/folders/zone_branch_tests.rs::refuses_a_bad_zone
- Refuse an empty zone naming it — src/folders/check_name_tests.rs::refuses_empty
- Refuse a zone over 100 bytes naming it — src/folders/check_name_tests.rs::refuses_101_bytes
- Refuse characters outside the allowed ASCII set — src/folders/check_name_tests.rs::refuses_other_characters["a/b"]
- Refuse a leading dot or dash — src/folders/check_name_tests.rs::refuses_leading_dot_or_dash
- Refuse a double dot — src/folders/check_name_tests.rs::refuses_double_dot
- Refuse a final .lock or dot — src/folders/check_name_tests.rs::refuses_lock_or_dot_ending

## Display for PlanError

- Prefix the reason with folder plan: and a space — src/folders/error/plan_error_display_tests.rs::display_prefixes_the_reason
- Keep the formatted reason through a standard error with no source — src/folders/error/plan_error_display_tests.rs::is_a_std_error_with_no_source

## Display for BelowFloor

- Show free, floor and estimated sweep bytes in decimal without a suffix when no reason is given — src/folders/below_floor_display_tests.rs::names_free_floor_and_sweep_bytes
- Append a supplied sweep reason in parentheses even for zero estimated bytes — src/folders/below_floor_display_tests.rs::adds_the_sweep_reason_when_given

## check_need_paths

- Keep clean relative paths unchanged — src/folders/need_path_tests.rs::a_clean_path_comes_back_as_is
- Preserve a leading dot in a component name — src/folders/need_path_tests.rs::a_dot_name_is_kept
- Strip a trailing slash — src/folders/need_path_tests.rs::a_trailing_slash_is_removed
- Keep cleaned paths in input order — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["a", "b/c", "d/"]]
- Deduplicate after cleaning at the first occurrence — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["b", "a/", "a"]]
- Return valid paths alongside all refusals in their respective input orders — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["../x", "a", ".", "b", "a/"]]
- An empty input gives two empty lists — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&[]]
- Report the same refused spelling only once — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["../x", "../x"]]
- Give a whole-tree reason for dot — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["."]]
- Name the original slash-terminated spelling on refusal — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["./"]]
- Return a refused parent path as given — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["../x"]]
- Pair the original line-breaking path with its reason — src/folders/check_need_paths_tests.rs::check_need_paths_cleans_dedupes_and_refuses_each[&["a\nb"]]
- Identify the escaped line break in the path error — src/folders/need_path_tests.rs::a_line_break_is_refused
- Pass through the sparse path component refusal — src/folders/need_path_tests.rs::a_sparse_paths_refusal_passes_through
- Refuse the whole tree even after trimming trailing slashes — src/folders/need_path_tests.rs::the_whole_tree_is_refused["."]

## gaps

- Return only needed paths not named in the work order — src/folders/gaps_tests.rs::only_the_needed_paths_outside_the_work_order_are_gaps
- Keep the order of the needed list — src/folders/gaps_tests.rs::gaps_keep_needed_paths_order
- Return no gaps when nothing is needed — src/folders/gaps_tests.rs::nothing_needed_has_no_gaps
- Return no gaps when all needed paths are listed — src/folders/gaps_tests.rs::needed_paths_the_work_order_covers_are_no_gaps

## requests_made

- Count a completed folder-branch creation under the zone's request prefix — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["one request made"]
- Count each distinct request branch — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["two requests"]
- Count a recreated branch only once — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["same request made twice"]
- Return zero for an empty log — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["no ops"]
- Do not count an uncompleted intent — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["intent only"]
- Ignore other operation kinds — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["another kind"]
- Do not count an update to an existing ref — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["ref already there"]
- Ignore requests in another zone — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["another zone"]
- Require the slash after the full zone name — src/folders/requests_made_tests.rs::requests_made_counts_distinct_request_branches_made_in_the_zone["zone a, ref under req/ab/"]

## Display for RecordError

- Prefix the reason with folder record and a colon and space — src/folders/error/record_error_display_tests.rs::text_is_folder_record_and_the_reason
- Keep the prefix and trailing space for an empty reason — src/folders/error/record_error_display_tests.rs::empty_reason_keeps_the_prefix

## AfterPublishError

- Name the zone when its squash is missing and say it was not moved — src/land/after_publish/after_publish_error_display_tests.rs::no_squash_of_names_the_zone_and_says_it_was_not_moved
- Preserve the Git diagnostic — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_git_error_keeps_the_git_diagnostic
- Render a squash error through its nested Git formatter — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_squash_error_runs_the_nested_git_formatter
- Render a join error through its own formatter — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_join_error_runs_the_join_formatter
- Render a land error through its nested oplog formatter — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_land_error_runs_the_nested_oplog_formatter
- Name the zone, tip and origin for unrelated history — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_unrelated_names_zone_tip_then_origin
- Name the original squash-of commit when it is not in the zone — src/land/after_publish/after_publish_error_display_tests.rs::after_publish_missing_source_names_the_original_oid
- Expose the inner Git error as the source — src/land/after_publish/after_publish_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner squash error as the source — src/land/after_publish/after_publish_error_source_tests.rs::squash_source_is_the_inner_squash_error
- Expose the inner join error as the source — src/land/after_publish/after_publish_error_source_tests.rs::join_source_is_the_inner_join_error
- Expose the inner land error as the source — src/land/after_publish/after_publish_error_source_tests.rs::land_source_is_the_inner_land_error
- Report no source for refusals made by after-publish itself — src/land/after_publish/after_publish_error_source_tests.rs::refusals_after_publish_makes_itself_have_no_source

## ZonePauseError

- Say why each pause write failed and that the pause was not written — src/land/after_publish/zone_pause_error_display_tests.rs::each_variant_says_why_and_that_the_pause_was_not_written
- Expose the inner Git error as the source — src/land/after_publish/zone_pause_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner guard error as the source of a write failure — src/land/after_publish/zone_pause_error_source_tests.rs::write_source_is_the_inner_guard_error
- Report no source for an unencodable path — src/land/after_publish/zone_pause_error_source_tests.rs::unencodable_has_no_source

## ZoneResolveError

- Describe each refusal and name the context it carries — src/land/after_publish/zone_resolve_error_display_tests.rs::each_variant_says_why_and_names_what_it_carries
- Expose the inner Git error as the source — src/land/after_publish/zone_resolve_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner join error as the source — src/land/after_publish/zone_resolve_error_source_tests.rs::join_source_is_the_inner_join_error
- Expose the inner oplog error as the source — src/land/after_publish/zone_resolve_error_source_tests.rs::oplog_source_is_the_inner_oplog_error
- Expose the inner guard error as the source of a write failure — src/land/after_publish/zone_resolve_error_source_tests.rs::write_source_is_the_inner_guard_error
- Expose the inner tree error as the source — src/land/after_publish/zone_resolve_error_source_tests.rs::tree_source_is_the_inner_tree_error
- Report no source for zone-resolve refusals and Files errors — src/land/after_publish/zone_resolve_error_source_tests.rs::refusals_the_zone_resolve_makes_itself_and_files_have_no_source

## ZoneResolved

- Compare Moved unequal when only not_replayed differs — src/land/after_publish/zone_resolved_tests.rs::zone_resolved_moved_and_paused_compare_by_not_replayed
- Compare Paused unequal when only not_replayed differs, its order included — src/land/after_publish/zone_resolved_tests.rs::zone_resolved_moved_and_paused_compare_by_not_replayed
- Compare Paused unequal when only the pause differs — src/land/after_publish/zone_resolved_tests.rs::zone_resolved_moved_and_paused_compare_by_not_replayed
- Compare Moved and Paused equal when every field is equal — src/land/after_publish/zone_resolved_tests.rs::zone_resolved_moved_and_paused_compare_by_not_replayed

## decode_zone_replay_state

- Read pause fields, paths, commit mappings and ref moves, with or without a final newline — src/land/after_publish/decode_zone_replay_state_tests.rs::decode_zone_replay_state_reads_saved_fields
- Read files_written in each state and both tip fields for a clean run — src/land/after_publish/decode_zone_replay_state_tests.rs::decode_zone_replay_state_reads_saved_fields
- Read each array empty or with several items, in order — src/land/after_publish/decode_zone_replay_state_tests.rs::decode_zone_replay_state_reads_saved_fields
- Reject missing, additional or reordered keys, malformed values, unpaired tip fields, unexpected whitespace and trailing text — src/land/after_publish/decode_zone_replay_state_tests.rs::decode_zone_replay_state_refuses_text_out_of_the_layout

## BackupError

- Name an invalid host and say no namespace was formed and nothing was moved — src/land/backup/backup_error_display_tests.rs::bad_host_text_is_the_host_why_no_backup_namespace_then_nothing_pushed_and_nothing_restored
- Name the refused ref, the specific refusal and the next step — src/land/backup/backup_error_display_tests.rs::refused_text_is_the_remote_refused_the_ref_each_refusals_why_what_moved_then_what_to_do
- Name the failed operation and its key and say nothing was restored — src/land/backup/backup_error_display_tests.rs::op_failed_text_is_the_op_its_key_failed_why_nothing_restored_then_what_to_do
- Name the repeated operation's key and say nothing moved — src/land/backup/backup_error_display_tests.rs::op_repeated_text_is_the_key_already_done_in_the_op_log_nothing_moved_then_what_to_do
- Name the open intent's operation and key and say nothing was pushed — src/land/backup/backup_error_display_tests.rs::intent_open_text_is_the_op_its_key_already_open_nothing_pushed_then_what_to_do
- Preserve the host lock diagnostic and say nothing was pushed or restored — src/land/backup/backup_error_display_tests.rs::host_text_is_the_backup_prefix_then_oplogs_own_text_then_nothing_pushed_or_restored
- Preserve the Git command, exit code and stderr in the backup diagnostic — src/land/backup/backup_error_display_tests.rs::git_text_is_the_backup_prefix_then_gitios_command_exit_code_and_stderr
- Preserve the oplog diagnostic in the backup diagnostic — src/land/backup/backup_error_display_tests.rs::oplog_text_is_the_backup_prefix_then_oplogs_own_text
- Expose the host lock error as the source — src/land/backup/backup_error_error_tests.rs::host_source_is_the_inner_lock_error
- Expose the inner Git error as the source — src/land/backup/backup_error_error_tests.rs::git_source_is_the_inner_git_error
- Expose the inner oplog error as the source — src/land/backup/backup_error_error_tests.rs::oplog_source_is_the_inner_oplog_error
- Report no source for refusals made by backup itself — src/land/backup/backup_error_error_tests.rs::refusals_backup_makes_itself_have_no_source

## PushPlan

- Compare equal when kind, refname, tip and kept all match — src/land/backup/push_plan_tests.rs::push_plan_equal_when_every_field_matches
- Compare unequal when kept is Some on one side and None on the other — src/land/backup/push_plan_tests.rs::push_plan_differs_when_kept_is_some_against_none
- Compare unequal when only kind or only refname differs — src/land/backup/push_plan_tests.rs::push_plan_differs_on_kind_and_refname

## BranchPush

- Carry the remote's id in RemoteAhead — src/land/backup/branch_push_tests.rs::branch_push_remote_ahead_carries_the_remote_id
- Compare RemoteAhead unequal to Diverged with the same remote id — src/land/backup/branch_push_tests.rs::branch_push_remote_ahead_differs_from_diverged_with_the_same_id
- Carry the pushed id and the kept ref name in Pushed — src/land/backup/branch_push_tests.rs::branch_push_pushed_carries_id_and_kept

## check_backup_host

- Refuse an empty host or one holding a slash with BadHost naming it, and accept any other — src/land/backup/check_backup_host_tests.rs::check_backup_host_refuses_an_empty_host_or_one_with_a_slash

## BisectError

- Name the missing origin ref and request a local branch — src/land/bisect/bisect_error_display_tests.rs::origin_missing_names_the_ref_and_says_to_name_a_local_branch
- Name the failed commit and the origin branch when the commit is not on origin — src/land/bisect/bisect_error_display_tests.rs::not_on_origin_names_the_commit_and_the_branch
- Name both commits when the last pass is off the first-parent line — src/land/bisect/bisect_error_display_tests.rs::off_the_line_names_both_commits
- Name the probe commit and command error when the probe cannot run — src/land/bisect/bisect_error_display_tests.rs::probe_could_not_run_names_the_commit_and_the_error
- Preserve the Git command, exit code and stderr without a prefix — src/land/bisect/bisect_error_display_tests.rs::git_text_is_gitios_command_exit_code_and_stderr_with_no_prefix
- Expose the inner Git error as the source — src/land/bisect/bisect_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner culprit error as the source — src/land/bisect/bisect_error_source_tests.rs::culprit_source_is_the_inner_culprit_error
- Report no source for refusals made by bisect itself — src/land/bisect/bisect_error_source_tests.rs::the_refusals_have_no_source

## BisectReport

- Explain no culprit when the failed commit passes — src/land/bisect/bisect_report_display_tests.rs::failed_passes_says_the_failed_commit_passes
- Explain no culprit when the last passing commit fails — src/land/bisect/bisect_report_display_tests.rs::last_pass_fails_says_the_last_passing_commit_fails
- Name the culprit commit, change and zone when both trailers are present — src/land/bisect/bisect_report_display_tests.rs::a_culprit_with_trailers_names_its_commit_change_and_zone
- Say when the culprit carries neither squash trailer — src/land/bisect/bisect_report_display_tests.rs::a_culprit_without_trailers_says_it_carries_none
- Name the missing zone trailer when only the change ID is present — src/land/bisect/bisect_report_display_tests.rs::a_culprit_without_a_zone_names_the_missing_zone_trailer
- Name the missing change ID trailer when only the zone is present — src/land/bisect/bisect_report_display_tests.rs::a_culprit_without_a_change_id_names_the_missing_change_id_trailer
- Indent probe results after the answer in run order — src/land/bisect/bisect_report_display_tests.rs::probes_follow_the_answer_indented_in_the_order_run

## CulpritError

- Name the commit, actual parent count and allowable parent counts for a landing — src/land/bisect/culprit_error_display_tests.rs::not_a_landing_names_the_commit_its_parents_and_what_a_landing_has
- Render a trailer error without a land prefix — src/land/bisect/culprit_error_display_tests.rs::culprit_trailers_display_is_the_inner_oplog_change_id_text_without_a_land_prefix
- Report no source when the commit is not a landing — src/land/bisect/culprit_error_source_tests.rs::not_a_landing_has_no_source
- Expose the inner trailer error as the source — src/land/bisect/culprit_error_source_tests.rs::trailers_source_is_the_inner_trailer_error

## Probe

- Report a passing commit as passed — src/land/bisect/probe_display_tests.rs::a_pass_reads_passed
- Name a failed command's exit code — src/land/bisect/probe_display_tests.rs::a_fail_names_its_exit_code
- Report when the failed command was killed by a signal — src/land/bisect/probe_display_tests.rs::a_signal_kill_says_so
- Report an integral timeout in whole seconds — src/land/bisect/probe_display_tests.rs::a_timeout_says_timed_out_with_whole_seconds
- Report a fractional-second timeout in milliseconds — src/land/bisect/probe_display_tests.rs::a_timeout_of_part_seconds_reads_in_milliseconds

## EvidenceError

- Name the evidence name or detail refused — src/land/evidence/evidence_error_display_tests.rs::evidence_error_names_what_was_refused
- Expose the inner Git error as the source — src/land/evidence/evidence_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner oplog error as the source — src/land/evidence/evidence_error_source_tests.rs::oplog_source_is_the_inner_oplog_error
- Report no source for refusals made by record-evidence itself — src/land/evidence/evidence_error_source_tests.rs::refusals_record_evidence_makes_itself_have_no_source

## evidence_items_text

- Render alternative names as one of a comma-separated list, and use semicolons between items when any item has alternatives — src/land/evidence/evidence_items_text_tests.rs::evidence_items_text_reads_each_list

## is_evidence_name

- Accept exactly 1 to 40 lowercase ASCII letters, digits or dashes — src/land/evidence/is_evidence_name_tests.rs::is_evidence_name_takes_lowercase_letters_digits_and_dashes_from_1_to_40_characters

## is_evidence_detail

- Accept a detail with no line feed and no carriage return anywhere — src/land/evidence/is_evidence_detail_tests.rs::is_evidence_detail_refuses_any_line_break

## item_alternatives

- Split a bar-separated item into its nonempty names in their original order — src/land/evidence/item_alternatives_tests.rs::item_alternatives_splits_each_item

## missing_items

- Return items in order when no nonempty alternative is a readable name — src/land/evidence/missing_items_tests.rs::missing_items_lists_each_item_no_readable_name_holds

## ChainError

- Name a Git failure or both paths when the chain resolves to the hooks directory — src/land/guard/chain_error_display_tests.rs::each_variant_reads_as_the_contract_says
- Expose the inner Git error as the source and no source for a hooks-directory refusal — src/land/guard/chain_error_source_tests.rs::source_is_the_inner_git_error_or_none

## GuardError

- Preserve the Git command, exit code and stderr in the guard diagnostic — src/land/guard/guard_error_display_tests.rs::git_text_is_git_failed_then_gitios_command_exit_code_and_stderr
- Name the path and I/O error — src/land/guard/guard_error_display_tests.rs::io_text_is_the_path_then_the_io_error_text
- Name a foreign hook file and the next step without overwriting it — src/land/guard/guard_error_display_tests.rs::foreign_hook_text_is_the_file_why_never_overwritten_then_what_to_do
- Name a malformed guard config file and its error — src/land/guard/guard_error_display_tests.rs::bad_config_text_is_the_file_not_a_guard_config_then_why
- Expose the inner Git error as the source — src/land/guard/guard_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner I/O error as the source — src/land/guard/guard_error_source_tests.rs::io_source_is_the_inner_io_error
- Report no source for a foreign hook refusal — src/land/guard/guard_error_source_tests.rs::foreign_hook_has_no_source
- Report no source for a malformed guard config — src/land/guard/guard_error_source_tests.rs::bad_config_has_no_source

## HooksPathError

- Describe a relative or shared hooks path and its configuration next step — src/land/guard/hooks_path_error_display_tests.rs::refusal_texts
- Expose the inner Git error as the source — src/land/guard/hooks_path_error_source_tests.rs::git_source_is_the_inner_git_error
- Report no source for relative or shared hooks path refusals — src/land/guard/hooks_path_error_source_tests.rs::refusals_have_no_source

## decide_chained_hook

- Select only a runnable file named for a Git hook in the resolved chain, with no selection for a refusal or absent chain — src/land/guard/decide_chained_hook_tests.rs::picks_the_chain_file_only_when_allowed_named_and_runnable

## guard_decide

- Guard prepared transactions and pre-push input for the guarded remote; refuse unreadable input and require exact intended moves for guarded refs unless the transaction is a no-op — src/land/guard/guard_decide_tests.rs::guard_decide_cases
- Apply the intended-move check and pack exceptions to protected branches and name promote as the next step for a refusal — src/land/guard/guard_decide_tests.rs::guard_decide_protected_branch
- Allow a line on an evidence record only as a creation under an intent listing it, or as a transaction pack's line; refuse its move, delete or symbolic value even under an intent, in either hook — src/land/guard/guard_decide_tests.rs::guard_decide_cases, src/land/guard/guard_decide_with_packs_tests.rs::guard_decide_with_packs_cases

## guard_decide_with_packs

- Decide as guard_decide, which allows transaction pack creates matching the resolved value and pack deletes matching the packed value on guarded branches and evidence refs, but not pre-push moves — src/land/guard/guard_decide_with_packs_tests.rs::guard_decide_with_packs_cases
- Allow a forward move of the origin branch under an intent listing it, judging no evidence — src/land/guard/guard_decide_with_packs_tests.rs::guard_decide_with_packs_origin_forward_under_intent_is_allowed

## resolve_chain

- Keep the chain unchanged if it is absolute as git reads it on the host OS (git_reads_absolute), otherwise resolve it under the provided top — src/land/guard/resolve_chain_tests.rs::resolves_absolute_as_is_and_relative_under_top

## chain_base

- Read nothing and answer None if the chain is absolute as git reads it on the host OS (git_reads_absolute) — src/land/guard/chain_base_tests.rs::chain_base
- Answer the toplevel as the base when it answers, and read nothing more — src/land/guard/chain_base_tests.rs::chain_base
- Answer the git dir when toplevel fails in the store of a bare repository: the first worktree entry is bare and the git dir is the common dir by realpath — src/land/guard/chain_base_tests.rs::chain_base
- Keep the toplevel failure in a bare store's linked worktree, where the git dir differs from the common dir — src/land/guard/chain_base_tests.rs::chain_base
- Keep the toplevel failure when the first worktree entry is not bare or the list is empty, without reading the git dir — src/land/guard/chain_base_tests.rs::chain_base
- Keep the toplevel failure when the worktree list cannot be read, without reading the git dir — src/land/guard/chain_base_tests.rs::chain_base
- Keep the toplevel failure when the git dir or the common dir cannot be read — src/land/guard/chain_base_tests.rs::chain_base

## CommitFilesError

- Say why each refusal wrote nothing, naming the commits, and show a paths or land error's own text unchanged — src/landing/commit_files_error_display_tests.rs::commit_files_error_display_says_why_or_passes_the_inner_text_through
- Expose the inner commit-paths error as the source — src/landing/commit_files_error_source_tests.rs::paths_source_is_the_inner_commit_paths_error
- Expose the inner land error as the source — src/landing/commit_files_error_source_tests.rs::land_source_is_the_inner_land_error
- Report no source for refusals made by commit-files itself — src/landing/commit_files_error_source_tests.rs::refusals_commit_files_makes_itself_have_no_source

## HookedCommitFilesCommitError

- Carry a commit-files error unchanged as CommitFiles — src/landing/hooked_commit_files_commit_error_from_tests.rs::a_commit_files_error_becomes_commit_files_with_the_same_refusal
- Map a commit-paths failure to CommitFiles(Paths) or Refused, keeping the path or the hook, code and output — src/landing/hooked_commit_files_commit_error_from_failure_tests.rs::a_commit_paths_failure_becomes_commit_files_paths_or_refused

## LandError

- Name the failed op and its key and say nothing was moved — src/landing/land_error_display_tests.rs::op_failed_names_the_op_and_its_key_and_says_nothing_moved
- Name the repeated op's key and say nothing was moved — src/landing/land_error_display_tests.rs::op_repeated_names_the_key_and_says_nothing_moved
- Name the squash commit without a zone and say nothing was moved — src/landing/land_error_display_tests.rs::no_zone_names_the_commit_and_says_nothing_moved
- Name both tips when no landing state exists and say nothing was moved — src/landing/land_error_display_tests.rs::no_landing_state_names_both_tips_and_says_nothing_moved
- Name both commits when integration is elsewhere and say nothing was moved — src/landing/land_error_display_tests.rs::integration_elsewhere_names_both_commits_and_says_nothing_moved
- Prefix a landing state error with landing — src/landing/land_error_display_tests.rs::state_is_prefixed_with_landing
- Expose the inner squash error as the source — src/landing/land_error_source_tests.rs::squash_source_is_the_inner_squash_error
- Expose the inner Git error as the source — src/landing/land_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner oplog error as the source — src/landing/land_error_source_tests.rs::oplog_source_is_the_inner_oplog_error
- Expose the inner trailer error as the source — src/landing/land_error_source_tests.rs::trailers_source_is_the_inner_trailer_error
- Expose the inner landing state error as the source — src/landing/land_error_source_tests.rs::state_source_is_the_inner_landing_state_error
- Report no source for refusals made by land itself — src/landing/land_error_source_tests.rs::refusals_land_makes_itself_have_no_source

## landing_name

- Give the zone alone when there is no request — src/landing/landing_name_tests.rs::landing_name_is_the_zone_or_zone_slash_request
- Give zone/request when there is a request — src/landing/landing_name_tests.rs::landing_name_is_the_zone_or_zone_slash_request

## LandingStateError

- Name the repository and show the Git error — src/landing/landing_state_error_display_tests.rs::git_names_the_repository_and_the_git_error
- Name the corrupt state's path and the reason — src/landing/landing_state_error_display_tests.rs::corrupt_names_the_path_and_the_reason
- Name the path that could not be read — src/landing/landing_state_error_display_tests.rs::read_names_the_path_and_says_it_could_not_be_read
- Name the path that could not be written — src/landing/landing_state_error_display_tests.rs::write_names_the_path_and_says_it_could_not_be_written
- Name the path that could not be removed — src/landing/landing_state_error_display_tests.rs::remove_names_the_path_and_says_it_could_not_be_removed
- Expose the inner Git error as the source — src/landing/landing_state_error_source_tests.rs::git_source_is_the_git_error
- Expose the io error as the source of a read failure — src/landing/landing_state_error_source_tests.rs::read_source_is_the_io_error
- Expose the io error as the source of a write failure — src/landing/landing_state_error_source_tests.rs::write_source_is_the_io_error
- Expose the io error as the source of a remove failure — src/landing/landing_state_error_source_tests.rs::remove_source_is_the_io_error
- Report no source for a corrupt state — src/landing/landing_state_error_source_tests.rs::corrupt_has_no_source

## PublishError

- Name the refused ref and each push or guard reason, and say nothing was published — src/landing/publish_error_display_tests.rs::push_refused_names_the_ref_and_each_reason
- Name the remote and the ref it lacks — src/landing/publish_error_display_tests.rs::remote_missing_names_the_remote_and_the_ref
- Name the push intent and say what to do next, whether it is open or done — src/landing/publish_error_display_tests.rs::push_intent_names_the_record_and_says_what_to_do_whether_open_or_done
- Name the branch and each checked-out path in order, then say nothing was pushed or moved — src/landing/publish_error_display_tests.rs::checked_out_names_each_path_in_order_then_says_nothing_was_pushed_or_moved
- Prefix a land error with publish — src/landing/publish_error_display_tests.rs::land_is_prefixed_with_publish
- Prefix a landing state error with publish — src/landing/publish_error_display_tests.rs::state_is_prefixed_with_publish
- Expose the inner squash error as the source — src/landing/publish_error_source_tests.rs::squash_source_is_the_inner_squash_error
- Expose the inner land error as the source — src/landing/publish_error_source_tests.rs::land_source_is_the_inner_land_error
- Expose the inner Git error as the source — src/landing/publish_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner oplog error as the source — src/landing/publish_error_source_tests.rs::oplog_source_is_the_inner_oplog_error
- Expose the inner landing state error as the source — src/landing/publish_error_source_tests.rs::state_source_is_the_inner_landing_state_error
- Report no source for refusals made by publish itself — src/landing/publish_error_source_tests.rs::refusals_publish_makes_itself_have_no_source

## PublishRecordedError

- Show a publish error's own text, and for an unrecorded push say pushed or refused and name the open intent — src/landing/publish_recorded_error_display_tests.rs::each_answer_reads_as_the_spec_says
- Expose the inner publish error as the source — src/landing/publish_recorded_error_source_tests.rs::publish_source_is_the_inner_publish_error
- Report no source for an unrecorded push — src/landing/publish_recorded_error_source_tests.rs::push_not_recorded_has_no_source

## HookedCommitSquashError

- Carry a squash error unchanged as Squash — src/landing/squash/hooked_commit_squash_error_from_tests.rs::a_squash_error_becomes_squash_with_the_same_refusal

## SquashError

- Name the missing ref and say no commit was written and no ref was moved — src/landing/squash/squash_error_display_tests.rs::ref_missing_text_is_the_ref_does_not_exist_then_no_commit_written_and_no_ref_moved
- Name the failed op and its key, say nothing was moved and what to do — src/landing/squash/squash_error_display_tests.rs::op_failed_text_is_the_op_its_key_failed_why_nothing_moved_then_what_to_do
- Name the repeated op's key, say nothing was moved and what to do — src/landing/squash/squash_error_display_tests.rs::op_repeated_text_is_the_key_already_done_in_the_op_log_nothing_moved_then_what_to_do
- Name the missing attribute source commit and say no commit was written and no ref was moved — src/landing/squash/squash_error_display_tests.rs::attr_source_missing_text_is_the_commit_does_not_exist_merge_cannot_read_attributes_then_no_commit_written_and_no_ref_moved
- Name the zone tip and origin that share no history and say nothing was squashed — src/landing/squash/squash_error_display_tests.rs::unrelated_text_is_the_zone_tip_shares_no_history_with_origin_then_nothing_squashed_and_no_ref_moved
- Show the Git error with no prefix — src/landing/squash/squash_error_display_tests.rs::git_text_is_gits_command_exit_code_and_stderr_with_no_prefix
- Prefix an oplog error with squash op log — src/landing/squash/squash_error_display_tests.rs::op_log_text_is_the_squash_prefix_then_op_logs_own_text
- Prefix a trailer error with squash trailers — src/landing/squash/squash_error_display_tests.rs::trailers_text_is_the_squash_prefix_git_trailers_failed_then_gits_command_exit_code_and_stderr
- Prefix a change ID error with squash change ID — src/landing/squash/squash_error_display_tests.rs::change_id_text_is_the_squash_prefix_not_a_change_id_the_text_then_the_reason
- Name the commit and its missing trailer and say what to do — src/landing/squash/squash_error_display_tests.rs::trailer_missing_text_names_the_commit_and_the_trailer_then_what_to_do
- Name the commit, the malformed trailer and its quoted value and say what to do — src/landing/squash/squash_error_display_tests.rs::trailer_malformed_text_names_the_commit_the_trailer_and_its_quoted_value_then_what_to_do
- Name the commit and the request lines expected and say what to do — src/landing/squash/squash_error_display_tests.rs::requests_malformed_text_names_the_commit_and_the_request_lines_expected_then_what_to_do
- Expose the inner Git error as the source — src/landing/squash/squash_error_error_tests.rs::git_source_is_the_inner_git_error
- Expose the inner oplog error as the source — src/landing/squash/squash_error_error_tests.rs::oplog_source_is_the_inner_oplog_error
- Expose the inner trailer error as the source — src/landing/squash/squash_error_error_tests.rs::trailers_source_is_the_inner_trailer_error
- Expose the inner change ID error as the source — src/landing/squash/squash_error_error_tests.rs::change_id_source_is_the_inner_change_id_error
- Report no source for refusals made by squash and read-squash themselves — src/landing/squash/squash_error_error_tests.rs::refusals_squash_and_read_squash_make_themselves_have_no_source

## SquashPartError

- Name both refs in the op refusals and say nothing was moved, show a squash error's own text, and name the unreadable part — src/landing/squash_part/squash_part_error_display_tests.rs::op_refusals_name_both_refs_and_say_nothing_moved
- Expose a wrapped join or squash error as the source and report none for a hook refusal — src/landing/squash_part/squash_part_error_source_tests.rs::a_wrapped_error_is_the_source_and_a_refusal_has_none

## squash_part_refs_joined

- Join the first two refnames with the joiner, leaving out later ones, and answer one or none alone — src/landing/squash_part/squash_part_refs_joined_tests.rs::joins_the_first_two_refnames

## SquashRequestError

- Name the moved ref in the op refusals, show a squash error's own text, and name the unreadable part — src/landing/request_squash/squash_request_error_display_tests.rs::squash_request_error_texts
- Map a hooked squash's OpRepeated and OpFailed to its own and wrap every other refusal as Squash — src/landing/request_squash/squash_request_error_from_hooked_tests.rs::squash_request_error_from_hooked
- Expose a wrapped join or squash error as the source and report none for a hook refusal — src/landing/request_squash/squash_request_error_source_tests.rs::squash_request_error_source

## PromoteError

- Name the branch, commits, ref, refusal or op at issue in each refusal — src/landing/promote/promote_error_display_tests.rs::refusals_name_the_values_at_issue
- Name the branch and each checked-out path in order, then say nothing was pushed or moved — src/landing/promote/promote_error_display_tests.rs::checked_out_names_each_path_in_order_then_says_nothing_was_pushed_or_moved
- Expose a wrapped Git or oplog error as the source and report none for a refusal — src/landing/promote/promote_error_source_tests.rs::only_wrapped_errors_have_sources

## check_protected_branch

- Refuse a branch that is not exactly one of the protected names with NotProtected naming it, and accept a listed one — src/landing/promote/check_protected_branch_tests.rs::check_protected_branch_refuses_a_branch_not_in_the_list

## RereviewError

- Name both commits and their change IDs when they are not the same change — src/landing/rereview/rereview_error_display_tests.rs::not_same_change_names_both_commits_and_ids
- Show none for a reviewed commit without a change ID — src/landing/rereview/rereview_error_display_tests.rs::not_same_change_without_reviewed_id_prints_none
- Name the commit that has no parent — src/landing/rereview/rereview_error_display_tests.rs::no_parent_names_the_commit
- Prefix a Git error with git failed — src/landing/rereview/rereview_error_display_tests.rs::rereview_git_display_adds_its_prefix_to_the_real_git_error_text
- Show a trailer error's own text with no prefix — src/landing/rereview/rereview_error_display_tests.rs::rereview_trailers_display_is_the_real_nested_op_log_git_text_without_a_land_prefix
- Expose the inner Git error as the source — src/landing/rereview/rereview_error_source_tests.rs::git_source_is_the_inner_git_error
- Expose the inner trailer error as the source — src/landing/rereview/rereview_error_source_tests.rs::trailers_source_is_the_inner_trailer_error
- Report no source when the commits are not the same change — src/landing/rereview/rereview_error_source_tests.rs::not_same_change_has_no_source
- Report no source when a commit has no parent — src/landing/rereview/rereview_error_source_tests.rs::no_parent_has_no_source

## WithdrawError

- Name the commit or op in each refusal and say nothing was moved — src/landing/withdraw/withdraw_error_display_tests.rs::each_refusal_names_the_commit_or_op_and_says_nothing_moved
- Expose a wrapped Git error as the source and report none for a refusal — src/landing/withdraw/withdraw_error_source_tests.rs::a_wrapped_error_is_the_source_and_a_refusal_has_none

## history_matches

- Match any exact moved ref, not prefixes or missing moves — src/op/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Ref("refs/heads/landing".into())]
- Match exact case-sensitive keys — src/op/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Key("LAND:A".into())]
- Match exact actors — src/op/history_matches_tests.rs::ref_matches_the_second_of_two_moves[Actor("agent-a".into())]

## encode_marked_record

- Encode a single line preserving an unmarked intent — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[(push(OpPhase::Intent, None), Vec::new(), None)]
- Encode a single line preserving a refusal with an escaped newline — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::StepRefused { why: "a\nb".into() }))]
- Encode a single line preserving a stale result with no actual value — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::Stale { refname: "refs/x".into(), actual: None }))]
- Encode a single line preserving an intent with a remote — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[(push(OpPhase::Intent, None), Vec::new(), Some("origin"))]
- Encode a single line preserving a move and its folder tree value — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[moved.clone()]
- Encode a single line preserving a move, escaped values and remote text — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[moved]
- Encode a single line preserving a NotMoved result, duplicate pairs and an empty remote — src/op/record_format/encode_marked_record_tests.rs::encoded_records_read_back[push(OpPhase::Failed, Some(OpResult::NotMoved { refs: Vec::new() }))]
- Omit absent remote and empty values — src/op/record_format/encode_marked_record_tests.rs::a_mark_goes_after_the_values
- Place a supplied remote last — src/op/record_format/encode_marked_record_tests.rs::a_mark_goes_after_the_values

## recovery_close_valued

- Done keeps ordered values and stamps the closing time and Moved — src/op/recovery_close_valued_tests.rs::done_closes_as_done_moved_keeping_the_values_in_order
- Failed keeps ordered values and records actual refs as NotMoved — src/op/recovery_close_valued_tests.rs::failed_closes_as_failed_not_moved_keeping_the_values_in_order
- Mixed refuses with the id, key and actual refs — src/op/recovery_close_valued_tests.rs::mixed_is_the_mixed_refusal_naming_op_key_and_refs

## find_undo_target

- Select the last done op matching any whole name, including an undo — src/op/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/a", "refs/b"])]
- Ignore intent and failed records — src/op/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/a"])]
- No match or empty scope gives none — src/op/undo/find_undo_target_tests.rs::picks_the_last_of_several[scope(&["refs/ab"])]

## plan_restore

- Use the last done value through the closing record — src/op/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left[("pivot", vec![now(MAIN, Some(C)), now(MAIN, Some(A))], vec![mv(MAIN, Some(C), B)])]
- Without an earlier move use the first later done move's old value — src/op/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left[("pivot", vec![now(OTHER, Some(B))], vec![mv(OTHER, Some(B), ZERO)])]
- Plan creates and deletions, omitting duplicates and unchanged values — src/op/undo/plan_restore_tests.rs::restores_to_what_the_ops_closing_record_left["failed"]
- Refuse an unknown id even without refs — src/op/undo/plan_restore_tests.rs::unknown_op_even_with_nothing_current
- Name a ref with no known value — src/op/undo/plan_restore_tests.rs::value_unknown_for_one_ref

## OLD_REFS

- Is the ref prefix before the rename, with its trailing slash — src/op/rename/old_refs_tests.rs::old_refs_is_the_mortar_prefix

## OLD_BACKUP_REFS

- Is the backup ref prefix before the rename, with its trailing slash — src/op/rename/old_backup_refs_tests.rs::old_backup_refs_is_the_mortar_backup_prefix

## NEW_REFS

- Is the ref prefix after the rename, with its trailing slash — src/op/rename/new_refs_tests.rs::new_refs_is_the_wuji_prefix

## NEW_BACKUP_REFS

- Is the backup ref prefix after the rename, with its trailing slash — src/op/rename/new_backup_refs_tests.rs::new_backup_refs_is_the_wuji_backup_prefix

## renamed_ref_name

- Move a name under the old prefix to the new prefix — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/mortar/heads/main"]
- Move a name under the old backup prefix to the new backup prefix — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/mortar-backup/heads/main"]
- Give none for the old prefix without its slash — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/mortar"]
- Give none for a longer name that only starts like the old prefix — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/mortarx/a"]
- Give none for an unrelated ref — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/heads/main"]
- Give none for a name already under the new prefix — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/wuji/a"]
- Give none for a name already under the new backup prefix — src/op/rename/renamed_ref_name_tests.rs::only_names_under_the_old_prefixes_are_renamed["refs/wuji-backup/a"]

## rename_ref_moves

- No refs give no moves — src/op/rename/rename_ref_moves_tests.rs::each_old_ref_is_created_under_its_new_name_then_deleted["no refs"]
- Create each new name then delete its old one, in ref order, skipping other refs — src/op/rename/rename_ref_moves_tests.rs::each_old_ref_is_created_under_its_new_name_then_deleted["old, other and backup refs"]
- Delete a ref with a 64-hex id with a 64-hex zero id — src/op/rename/rename_ref_moves_tests.rs::each_old_ref_is_created_under_its_new_name_then_deleted["64-hex id"]

## rename_refs_op

- Carry the given id, time, actor and moves, the rename kind and reason, and a key naming each deleted ref and its id in move order — src/op/rename/rename_refs_op_tests.rs::the_op_carries_its_moves_and_a_key_of_the_deleted_refs["two renamed refs"]
- No moves give a key with no refs — src/op/rename/rename_refs_op_tests.rs::the_op_carries_its_moves_and_a_key_of_the_deleted_refs["no moves"]

## RENAME_REFS_KIND

- Is the op kind rename-refs — src/op/rename/rename_refs_kind_tests.rs::rename_refs_kind_is_rename_refs

## RENAME_REFS_REASON

- Is the sentence naming the old and new prefixes — src/op/rename/rename_refs_reason_tests.rs::rename_refs_reason_names_both_moves

## LockStaleness

- Is Stale or Held, compared by value — src/decide_lock_staleness_tests.rs::decide_lock_staleness

## decide_lock_staleness

- A holder on another host is Held whatever the pid state — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- A holder whose host differs only by a `.local` suffix or a trailing dot is on this host — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Dead is Stale — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Zombie is Stale — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Alive with a start different from the holder's is Stale — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Alive with the holder's start is Held — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Alive when the holder has no start is Held — src/decide_lock_staleness_tests.rs::decide_lock_staleness
- Alive with no start is Held — src/decide_lock_staleness_tests.rs::decide_lock_staleness

## local_host_name

- A name with no dot is returned as is — src/local_host_name_tests.rs::local_host_name
- A `.local` suffix is removed, in any case — src/local_host_name_tests.rs::local_host_name
- A trailing dot is removed before the suffix — src/local_host_name_tests.rs::local_host_name
- A name with an empty first label is returned as is — src/local_host_name_tests.rs::local_host_name
- Only a single label before `.local` is stripped (a.b.local stays) — src/local_host_name_tests.rs::local_host_name
- Another suffix is kept — src/local_host_name_tests.rs::local_host_name
