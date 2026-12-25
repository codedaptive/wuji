use crate::{decode_marked_line, LineError, MarkedRecord};

pub fn decode_marked_segment(segment: &[u8]) -> Result<MarkedRecord, LineError> {
    match std::str::from_utf8(segment) {
        Ok(text) => decode_marked_line(text),
        Err(e) if e.error_len().is_none() => Err(LineError::Torn),
        Err(e) => Err(LineError::Malformed(format!(
            "not UTF-8 at byte {}",
            e.valid_up_to()
        ))),
    }
}
