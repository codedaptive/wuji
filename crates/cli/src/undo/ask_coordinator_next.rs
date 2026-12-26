use verbs::report::Holder;

pub fn ask_coordinator_next(op_id: &str, holder: Holder) -> String {
    format!("leave the files as they are; ask {} if op {op_id} must still be undone", holder.overseer())
}
