use crate::{decode_marked_log, unmarked_log, OplogError, ValuedLog};

pub fn decode_valued_log(bytes: &[u8]) -> Result<ValuedLog, OplogError> {
    decode_marked_log(bytes).map(unmarked_log)
}
