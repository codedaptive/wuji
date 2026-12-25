//! note_recovered: keeps what a start-up recover returned, for the MOOT-aware mode (SPEC-cli 01).
//! No unit test: it writes the process-wide RECOVERED; the integration target crates/cli/tests/moot_runs covers it
//! through the ccwuji binary (the run after a killed land).

use wuji_types::OpRecord;

use super::RECOVERED;

/// Appends `records` to RECOVERED. A poisoned lock is ignored: the records are dropped and nothing panics, since
/// the mode must never change the answer.
pub fn note_recovered(records: &[OpRecord]) {
    if let Ok(mut recovered) = RECOVERED.lock() {
        recovered.extend_from_slice(records);
    }
}
