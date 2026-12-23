use super::find_done_in;
use wuji_types::OpRecord;

/// The first record in `records` with phase Done and this key. Intent and failed records do not count:
/// an op that failed or never closed may run again.
pub fn find_done_record<'a>(records: &'a [OpRecord], key: &str) -> Option<&'a OpRecord> {
    find_done_in(records, key, |r| r)
}
