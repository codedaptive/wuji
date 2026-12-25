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

## measure_entry

- Count a folder's mtime but not its length — src/system/measure_entry_tests.rs::measure_entry [folder]
- Add a file's length — src/system/measure_entry_tests.rs::measure_entry [file]
- Add the length of a link's target text — src/system/measure_entry_tests.rs::measure_entry [link]
- Add the length of any other non-folder entry — src/system/measure_entry_tests.rs::measure_entry [other]
- Cap the byte total at u64::MAX on overflow — src/system/measure_entry_tests.rs::measure_entry [saturation]
- Keep the newest time when the entry's mtime is unknown — src/system/measure_entry_tests.rs::measure_entry [unknown mtime]
- Keep the newest time when the entry is older — src/system/measure_entry_tests.rs::measure_entry [older mtime]
- Record the first known mtime even when it is zero — src/system/measure_entry_tests.rs::measure_entry [first mtime]

## ancestor_link_why

- Name the parent's symlink `build` and directory `build/out` and say nothing was copied — src/system/ancestor_link_why_tests.rs::ancestor_link_why_names_the_side_the_link_and_the_dir [parent's]
- Name the folder's symlink `a/b` and directory `a/b/out` and say nothing was copied — src/system/ancestor_link_why_tests.rs::ancestor_link_why_names_the_side_the_link_and_the_dir [folder's]

## Display for JoinError

- Display Git arguments, exit code and stderr — src/join/join_error_display_tests.rs::git_shows_args_code_and_stderr
- Name missing onto and explain why attributes cannot be read — src/join/join_error_display_tests.rs::onto_missing_says_attributes_cannot_be_read
- Name the missing tip ref — src/join/join_error_display_tests.rs::tip_missing_names_the_tip["refs/heads/topic"]
- Name the missing tip by object ID — src/join/join_error_display_tests.rs::tip_missing_names_the_tip[ID]
- Name the merge commit and require one parent — src/join/join_error_display_tests.rs::merge_commit_says_one_parent_only
- Name the root commit and require one parent — src/join/join_error_display_tests.rs::root_commit_says_one_parent_only
- Name the tip ref omitted from replay updates — src/join/join_error_display_tests.rs::tip_not_replayed_names_the_ref
- Identify the commit and explain the empty author date refusal — src/join/join_error_display_tests.rs::empty_author_date_names_the_commit_and_says_why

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

## find_local_done_in

- Give the first done record for the key with no remote mark, skipping a remote-marked done ahead of it — src/op/find_local_done_in_tests.rs::find_local_done_in_cases
- Give none for an intent alone or a done record of another key — src/op/find_local_done_in_tests.rs::find_local_done_in_cases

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
