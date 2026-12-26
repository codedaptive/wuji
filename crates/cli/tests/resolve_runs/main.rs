//! resolve and the next join after it through the built ccwuji binary, against throwaway repositories with
//! real Git. objects and paused are the paused-join fixtures.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod resolve_first_runs;
mod resolve_finishes;
mod resolve_receipts_tests;
mod resolve_base_tests;
mod resolve_partners_tests;
mod resolve_partners_conflict_tests;
mod resolve_unusual;
mod resolve_refusals;
mod checkout_snapshot_ref_tests;
#[cfg(unix)]
mod checkout_resolve_base_read_tests;
mod resolve_move_refusal_tests;
mod resolve_pending;
mod resolve_paused_after_join;
mod resolve_bridge_continue_tests;
mod resolve_clean_rerun;
// A signal: its one test SIGKILLs resolve at testkit's #!/bin/sh git shim and reads the signal.
#[cfg(unix)]
mod resolve_catch_up;
mod objects;
mod paused;
