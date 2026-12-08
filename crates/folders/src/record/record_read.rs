//! A folder record as read from its text: the record and what its file keeps beside it.
//! A bare type; decode_record_and_partners_tests and encode_record_and_partners_tests exercise it.

use super::{FolderRecord, RecordedBase, RequestPartner};

/// A folder record and what its file keeps beside it, as decode_record_and_partners reads them and
/// encode_record_and_partners writes them: the volume it names (None when it names none), a request's partners
/// (empty when it names none) and a zone folder's merge (None when it names none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordRead {
    pub record: FolderRecord,
    pub volume: Option<u64>,
    pub partners: Vec<RequestPartner>,
    pub merge: Option<RecordedBase>,
}
