//! A record's "volume" value back to the volume.
//! record_volume_tests covers it; decode_record_and_partners_tests covers its refusals through the decoder.

use super::RecordJsonValue;

/// The volume in `slot`, the "volume" key's value or None when absent, which is no volume. Any kind of record may
/// have the key. When present it is a string of decimal digits with no leading zero (but "0" itself) that fits a
/// u64; anything else is refused, naming the value when it is a string.
pub(crate) fn record_volume(slot: Option<RecordJsonValue>) -> Result<Option<u64>, String> {
    let text = match slot {
        None => return Ok(None),
        Some(RecordJsonValue::String(text)) => text,
        Some(_) => return Err("volume is not a string".to_string()),
    };
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    match text.parse::<u64>() {
        Ok(volume) if digits && !leading_zero => Ok(Some(volume)),
        _ => Err(format!("volume {text:?} is not a decimal number from 0 to {} with no leading zero", u64::MAX)),
    }
}
