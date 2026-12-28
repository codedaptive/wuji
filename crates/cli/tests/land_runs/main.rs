//! squash (with and without --message, and with --fix or --without), withdraw, re-review, back-out, publish
//! (including --no-push and --catch-up), the land flow and commit-files (including hooks) through the built ccwuji
//! binary, against throwaway repositories with real Git.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod evidence_key_tests;
mod run_squash_tests;
mod run_receipts_settling_tests;
#[cfg(unix)]
mod run_after_publish_vanished_tests;
mod run_squash_part_tests;
mod run_rereview_tests;
mod run_rereview_savings_tests;
mod run_rereview_same_patch_tests;
mod run_back_out_tests;
mod run_publish_tests;
mod run_publish_catch_up_tests;
mod run_publish_hotfix_catch_up_tests;
// An exec bit and a FIFO: its tests push through a #!/bin/sh pre-push hook blocked on a mkfifo pipe.
#[cfg(unix)]
mod run_publish_not_recorded_tests;
// An exec bit and a FIFO: it writes a #!/bin/sh pre-push hook blocked on a mkfifo pipe.
#[cfg(unix)]
mod during_push;
mod run_publish_hotfix_tests;
mod run_publish_no_push_tests;
mod land_flow;
mod run_withdraw_tests;
mod run_squash_message_tests;
mod run_commit_files_tests;
mod run_commit_files_hooks_tests;
