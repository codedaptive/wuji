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

## GitError::is_unavailable

- Reject the bare message with arguments — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject unrelated refusals — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a trailing newline on the bare message — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Recognize a reason with no arguments or exit code — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a reason with arguments — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a reason with an exit code — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion
- Reject a missing space after the colon — src/git_error_is_unavailable_tests.rs::is_unavailable_only_for_the_unavailable_conversion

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
