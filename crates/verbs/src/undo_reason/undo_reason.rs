pub fn undo_reason(kind: &str, op_id: &str) -> String {
    format!("undo of {kind} op {op_id}")
}
