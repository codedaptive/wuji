use super::RefMove;

pub(crate) fn move_changes(m: &RefMove) -> bool {
    match &m.old {
        None => !m.new.is_zero(),
        Some(old) => *old != m.new,
    }
}
