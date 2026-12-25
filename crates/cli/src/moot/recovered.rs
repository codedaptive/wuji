//! RECOVERED: the records oplog recover closed in this run, for the MOOT record's `recovery` kind and `ops`
//! (SPEC-cli 01, "The MOOT-aware mode").
//! A static, no unit test: the lock helpers fill it through note_recovered and hand_to_moot reads it; the
//! integration target crates/cli/tests/moot_runs covers both through the ccwuji binary.

use std::sync::Mutex;

use wuji_types::OpRecord;

/// Every record each start-up recover of this process returned, in the order they came back.
pub static RECOVERED: Mutex<Vec<OpRecord>> = Mutex::new(Vec::new());
