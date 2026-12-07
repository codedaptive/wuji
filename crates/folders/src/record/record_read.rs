//! A folder record as read from its text: the record, the volume it names and its partners.
//! A bare type alias; decode_record_and_partners_tests exercises it.

use super::{FolderRecord, RequestPartner};

/// A folder record, the volume it names (None when it names none) and its partners (empty when it names none), as
/// decode_record_and_partners reads them and encode_record_and_partners writes them.
pub(crate) type RecordRead = (FolderRecord, Option<u64>, Vec<RequestPartner>);
