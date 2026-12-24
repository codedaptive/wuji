use wuji_types::MarkedRecord;
use crate::store::LineError;

use super::decode_marked_line;

/// decode_marked_line on `segment` read as UTF-8. UTF-8 cut short at the segment's end is Torn (a write
/// stopped mid-character); any other invalid UTF-8 is Malformed with the byte where it goes wrong.
pub(crate) fn decode_marked_segment(segment: &[u8]) -> Result<MarkedRecord, LineError> {
    match std::str::from_utf8(segment) {
        Ok(text) => decode_marked_line(text),
        Err(e) if e.error_len().is_none() => Err(LineError::Torn),
        Err(e) => Err(LineError::Malformed(format!(
            "not UTF-8 at byte {}",
            e.valid_up_to()
        ))),
    }
}
