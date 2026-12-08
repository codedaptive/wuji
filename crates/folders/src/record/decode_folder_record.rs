//! A folder record's JSON text back to the record.

use super::decode_record_and_partners::decode_record_and_partners;
use super::{FolderRecord, RecordError};

/// The record in `text`, the strict inverse of encode_record_and_partners: it accepts and refuses exactly what
/// decode_record_and_partners does. A record's "volume", a request record's "partners" and a zone record's "merge"
/// are accepted and dropped from the answer; read_record_and_partners returns all three, read_recorded_base the
/// partners.
pub fn decode_folder_record(text: &str) -> Result<FolderRecord, RecordError> {
    decode_record_and_partners(text).map(|read| read.record)
}
