//! What a folder stands on, as its record says: a request folder's base, or a zone folder's merge.
//! A bare type; the partner_base integration tests exercise it.

use wuji_types::Oid;

use super::RequestPartner;

/// `base` is the commit the folder stands on; `partners` are the partners merged into it, in the order they were
/// merged, and empty for a plain request. A request's partners may be zones or requests of them; a zone folder's
/// merge holds zones only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedBase {
    pub base: Oid,
    pub partners: Vec<RequestPartner>,
}
