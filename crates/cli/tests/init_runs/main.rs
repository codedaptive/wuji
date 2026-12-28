//! Runs `ccwuji init` through the built ccwuji binary, against throwaway repositories with real Git.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod init_checkpoint_remote_tests;
mod evidence_key_tests;
mod init_receipts_tests;
mod init_shared_hooks;
mod zone_set_tests;
