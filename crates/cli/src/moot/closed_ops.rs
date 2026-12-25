//! closed_ops: the intents a start-up recover closed, as a record's `ops` (SPEC-cli 01, "The MOOT-aware mode").

use wuji_types::{OpPhase, OpRecord};

/// For each record in order: its op id with "done" for phase Done, "rolled-back" for Failed; an Intent is skipped.
pub fn closed_ops(records: &[OpRecord]) -> Vec<(String, &'static str)> {
    records
        .iter()
        .filter_map(|record| match record.phase {
            OpPhase::Done => Some((record.op_id.clone(), "done")),
            OpPhase::Failed => Some((record.op_id.clone(), "rolled-back")),
            OpPhase::Intent => None,
        })
        .collect()
}
