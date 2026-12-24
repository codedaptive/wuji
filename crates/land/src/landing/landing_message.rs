use wuji_types::ChangeId;

pub(crate) fn landing_message(change_id: &ChangeId, name: &str) -> String {
    format!("land {change_id} ({name})\n")
}
