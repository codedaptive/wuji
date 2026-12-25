# testkit conditions

## TestRepo::new

- Create independent temporary repositories — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close
- Initialize HEAD on main — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close
- Return the canonical path recognized by Git — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close
- Configure the local test name and email — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close
- Remove only the owned repository on drop — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close

## TestRepo::new_bare

- Create a bare SHA-1 repository on main in a folder `store` inside a canonical temporary folder, so siblings of the store are removed with it on drop — crates/gitio/tests/contract.rs::repo_bare::bare_toplevel_refuses
- Configure the local test name and email, so a commit can be made in the store — crates/gitio/tests/contract.rs::repo_bare::bare_linked_toplevel_is_its_own_folder

## TestRepo::close

- Remove the owned repository explicitly — tests/support.rs::repositories_are_initialized_independently_and_removed_on_drop_or_close

## strip_verbatim_prefix

- Strip verbatim drive prefixes including lowercase drives and roots — src/strip_verbatim_prefix_tests.rs::strips_the_verbatim_prefix_from_disk_and_unc_paths_only
- Convert verbatim UNC to ordinary UNC — src/strip_verbatim_prefix_tests.rs::strips_the_verbatim_prefix_from_disk_and_unc_paths_only
- Keep volume paths and verbatim paths without drives — src/strip_verbatim_prefix_tests.rs::strips_the_verbatim_prefix_from_disk_and_unc_paths_only
- Leave ordinary disk, UNC, device and Unix paths unchanged — src/strip_verbatim_prefix_tests.rs::strips_the_verbatim_prefix_from_disk_and_unc_paths_only

## path_with_first

- Prepend the supplied directory — tests/path_shim.rs::path_shim_intercepts_and_delegates
- Keep subsequent entries in order — tests/path_shim.rs::path_shim_intercepts_and_delegates
- Leave the parent PATH unchanged — tests/path_shim.rs::path_shim_intercepts_and_delegates

## real_git

- Locate an absolute Git executable that answers the version query — tests/path_shim.rs::path_shim_real_git_is_an_absolute_git_file

## raw_git

- Send supplied bytes to standard input — tests/raw_git.rs::raw_git_cases
- Pass child environment entries — tests/raw_git.rs::raw_git_cases
- Run in the supplied subdirectory — tests/raw_git.rs::raw_git_cases
- Panic on failure with command, exit code and stderr — tests/raw_git.rs::raw_git_cases

## raw_git_output

- Return a quiet nonzero exit and its empty streams without panicking — tests/raw_git.rs::raw_git_output_cases
- Bypass a Git shim in the supplied child PATH — tests/raw_git.rs::raw_git_output_bypasses_child_path_shim
- Use the real Git even when a worker starts with a shim first — tests/raw_git.rs::raw_git_output_bypasses_child_path_shim

## test_child

- Select the requested worker alone — tests/support.rs::shared_child_selector_runs_the_requested_worker_with_its_environment
- Pass the caller’s environment to that worker — tests/support.rs::shared_child_selector_runs_the_requested_worker_with_its_environment

## write_git_shim

- Write an owner-only executable — tests/support.rs::executable_shim_delegates_arguments_to_real_git_in_the_owned_repository
- Delegate arguments to Git in the intended repository — tests/support.rs::executable_shim_delegates_arguments_to_real_git_in_the_owned_repository

## write_git_path_shim

- Install the shim as git in the requested folder — tests/path_shim.rs::path_shim_intercepts_and_delegates
- Intercept matching calls — tests/path_shim.rs::path_shim_intercepts_and_delegates
- Delegate other calls to the real Git — tests/path_shim.rs::path_shim_intercepts_and_delegates

## write_git_path_kill_shim

- Stop at the selected ref update before or after it takes effect — tests/path_kill_shim.rs::path_kill_shim_stops_at_the_selected_ref_update

## write_git_path_first_call_kill_shim

- Skip calls before the gate opens — tests/path_first_call_kill_shim.rs::path_first_call_kill_shim_kills_the_first_call_after_the_gate_opens
- Stop at the first call after the gate opens — tests/path_first_call_kill_shim.rs::path_first_call_kill_shim_kills_the_first_call_after_the_gate_opens

## write_git_path_verb_kill_shim

- Count only the selected Git verb when choosing the call to stop — tests/path_kill_shim.rs::path_verb_kill_shim_counts_only_the_selected_verb

## read_git_path_verb_kill_count

- Return zero before a matching invocation — tests/read_git_path_verb_kill_count.rs::read_git_path_verb_kill_count_counts_only_the_shim_verb
- Count matching invocations only — tests/read_git_path_verb_kill_count.rs::read_git_path_verb_kill_count_counts_only_the_shim_verb

## run_with_kill_gate

- Return ordinary stdout and stderr when the worker exits before the gate — tests/kill_gate.rs::early_normal_exit_returns_its_output_without_waiting_for_an_unentered_gate
- Clean up the unused gate — tests/kill_gate.rs::early_normal_exit_returns_its_output_without_waiting_for_an_unentered_gate
- Report an unarmed crash when the worker dies without a FIFO reader — tests/kill_gate.rs::killed_worker_without_a_fifo_reader_returns_an_unarmed_boundary_error
- Clean up after an unarmed crash — tests/kill_gate.rs::killed_worker_without_a_fifo_reader_returns_an_unarmed_boundary_error
- Return the signal status at the selected ref update — tests/path_kill_shim.rs::path_kill_shim_stops_at_the_selected_ref_update
