//! The open-intent decision for one op over op log lines given newest first.
//! open_intent_in_lines_tests covers it: the lines are bytes in memory, so they are unit tests.

use crate::store::{decode_marked_segment, LineError, OpPhase, OplogError, RefMove};

/// `op_id`'s planned moves when its newest record in `lines` (newest first) is its Intent; None when that
/// record is a Done or Failed (whatever its kind, result, values or remote mark) or when no record has that
/// op_id. A torn line is skipped; any other bad line met before the answer is Malformed with no line number,
/// and an Err item met before it is returned. Pulls no line past the answer. The guard hook allows a change
/// to the origin or integration branch only when it is listed here with the same ref, old and new.
pub(crate) fn open_intent_in_lines<I>(lines: I, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError>
where
    I: IntoIterator<Item = Result<Vec<u8>, OplogError>>,
{
    for line in lines {
        let marked = match decode_marked_segment(&line?) {
            Ok(marked) => marked,
            Err(LineError::Torn) => continue,
            Err(LineError::Malformed(reason)) => {
                return Err(OplogError::Malformed { line: None, reason })
            }
        };
        if marked.record.op_id != op_id {
            continue;
        }
        return Ok(match marked.record.phase {
            OpPhase::Intent => Some(marked.record.moves),
            OpPhase::Done | OpPhase::Failed => None,
        });
    }
    Ok(None)
}
