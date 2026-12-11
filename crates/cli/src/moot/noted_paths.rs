//! NOTED_PATHS: the overlapping paths an overlap answer found, for the MOOT record's `paths` (SPEC-cli 01, "The
//! MOOT-aware mode").
//! A static, no unit test: run_overlap fills it through note_paths and hand_to_moot reads it; the integration
//! target crates/cli/tests/moot_runs covers both through the ccwuji binary.

use std::sync::Mutex;

/// Each path once, as display text, in the order note_paths first met it.
pub static NOTED_PATHS: Mutex<Vec<String>> = Mutex::new(Vec::new());
