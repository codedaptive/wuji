use crate::{decode_marked_segment, LineError, MarkedLog, OplogError};

pub fn decode_marked_log(bytes: &[u8]) -> Result<MarkedLog, OplogError> {
    let mut log = MarkedLog::default();
    for (index, segment) in bytes.split(|b| *b == b'\n').enumerate() {
        let line = index + 1;
        if segment.is_empty() {
            continue;
        }
        match decode_marked_segment(segment) {
            Ok(record) => log.records.push(record),
            Err(LineError::Torn) => log.torn_lines.push(line),
            Err(LineError::Malformed(reason)) => {
                return Err(OplogError::Malformed {
                    line: Some(line),
                    reason,
                })
            }
        }
    }
    Ok(log)
}
