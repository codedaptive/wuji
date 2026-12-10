//! ask_coordinator_next: the next step of an undo refused because the values an op recorded cannot be read back.
//! restore_check_report and restore_failed_report both give it, so the text lives here once.

/// "leave the files as they are; ask the zone's coordinator if op `op_id` must still be undone". A recorded value
/// that cannot be read back never becomes readable, so neither a repeat nor new work clears the refusal.
pub fn ask_coordinator_next(op_id: &str) -> String {
    format!("leave the files as they are; ask the zone's coordinator if op {op_id} must still be undone")
}
