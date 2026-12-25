use wuji_types::JOIN_STATE;
use wuji_types::ValuedRecord;

pub fn is_resolve_step(valued: &ValuedRecord) -> bool {
    valued.record.kind == "join-rebase" && valued.values.iter().any(|(name, _)| name == JOIN_STATE)
}
