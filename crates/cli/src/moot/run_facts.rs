//! RUN_FACTS: what the shell knew of this run, for its MOOT record (SPEC-cli 01, "The MOOT-aware mode").
//! A static, no unit test: shell::run_in sets it once its context is built and hand_to_moot reads it after the
//! answer is written; the integration target crates/cli/tests/moot_runs covers both through the ccwuji binary.

use std::sync::OnceLock;

use super::MootFacts;

/// Set once per process, by run_in, from facts_from_context; unset when no context was built (a usage error, a
/// refused folder read), and hand_to_moot then reads the defaults.
pub static RUN_FACTS: OnceLock<MootFacts> = OnceLock::new();
