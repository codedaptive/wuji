//! What Wuji records about a folder it made, kept in that folder's git dir.
//! A bare type; encode_folder_record_tests and decode_folder_record_tests exercise it.

use wuji_types::Oid;

use super::FolderKind;

/// A folder's record. `request` names the request for a Request or an Attempt folder and is None for a Zone
/// folder; decode_folder_record refuses any other pairing. The volume the folder was made on, a request's partners
/// (zones or requests of them) and the merge a zone folder stands on are kept in the same file beside it, not in
/// this type: encode_record_and_partners writes them and decode_record_and_partners reads them back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRecord {
    pub kind: FolderKind,
    pub zone: String,
    pub request: Option<String>,
    /// The commit the folder was cut from.
    pub base: Oid,
    pub work_order_paths: Vec<String>,
    pub needed_paths: Vec<String>,
    /// The branch the folder was cut from; None for a zone folder.
    pub parent: Option<String>,
}
