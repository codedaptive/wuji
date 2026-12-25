use wuji_types::{OpPhase, OplogError, RefMove};
use crate::store::{decode_marked_segment, LineError};

pub(crate) fn open_intent_in_lines(
    read_back: impl FnOnce(&mut dyn FnMut(&[u8]) -> bool) -> Result<(), OplogError>,
    op_id: &str,
) -> Result<Option<Vec<RefMove>>, OplogError> {
    let mut answer = Ok(None);
    read_back(&mut |line| {
        match decode_marked_segment(line) {
            Err(LineError::Torn) => return true,
            Err(LineError::Malformed(reason)) => answer = Err(OplogError::Malformed { line: None, reason }),
            Ok(marked) if marked.record.op_id != op_id => return true,
            Ok(marked) if marked.record.phase == OpPhase::Intent => answer = Ok(Some(marked.record.moves)),
            Ok(_) => {}
        }
        false
    })?;
    answer
}
