//! The folder verbs through the built ccwuji binary, against throwaway repositories with real Git: each
//! run_folder_* module drives one folder verb (zone, request, remove with and without --drop,
//! attempts, keep, drop, refresh), and commit-files in zone and request folders.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod run_folder_zone_tests;
mod run_folder_request_tests;
mod partner_cut_tests;
mod partner_merge_tests;
mod run_folder_remove_tests;
mod remove_gone_held_tests;
mod run_folder_remove_drop_tests;
mod drop_partner_of_tests;
mod set_aside_support;
mod set_aside_remove_tests;
mod set_aside_attempts_tests;
mod set_aside_keep_move_tests;
mod set_aside_refusal_tests;
mod remove_receipts_joined_tests;
mod run_folder_attempts_tests;
mod keep_fixture;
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
