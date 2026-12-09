//! CHAINED_EXIT: the exit code of the repository's own hook that `ccwuji guard-hook` ran, set once by
//! run_chained_hook and returned by main_entry in place of the report's exit. A bare static with no logic of its
//! own, so it has no unit test; crates/cli/tests/guard_runs/guard_chain.rs checks the code the binary exits with.

use std::sync::OnceLock;

/// Set only when a chained hook exited with a code; unset for every other run of the binary.
pub static CHAINED_EXIT: OnceLock<i32> = OnceLock::new();
