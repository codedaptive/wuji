#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
#[allow(dead_code)]
#[path = "../status_need_runs/observe.rs"]
mod observe;
#[allow(dead_code)]
#[path = "../status_need_runs/need_fixture.rs"]
mod need_fixture;
mod run_folder_zone_tests;
mod run_folder_request_tests;
mod run_folder_new_tests;
mod restart_in_checkout_tests;
mod partner_cut_tests;
mod partner_merge_tests;
mod partner_pin_abbrev_tests;
mod run_folder_remove_tests;
mod remove_gone_held_tests;
mod run_folder_remove_drop_tests;
mod wait_line_tests;
mod need_folders_wait;
mod drop_partner_of_tests;
mod set_aside_support;
mod set_aside_shape;
mod set_aside_remove_tests;
mod set_aside_attempts_tests;
mod set_aside_keep_move_tests;
mod set_aside_refusal_tests;
mod remove_receipts_joined_tests;
mod run_folder_attempts_tests;
mod keep_fixture;
#[cfg(unix)]
mod folder_move_kill_tests;
mod run_folder_keep_tests;
mod run_folder_drop_tests;
mod run_folder_refresh_tests;
mod run_folder_refresh_with_tests;
mod run_folder_release_tests;
mod release_receipts_tests;
mod partner_receipts_tests;
mod run_folder_widen_narrow_tests;
mod run_commit_files_tests;
mod keep_pending_tests;
