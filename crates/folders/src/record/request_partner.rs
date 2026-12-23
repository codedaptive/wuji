//! One partner merged into a folder's base: a zone, or one open request of a zone.
//! A bare type; partner_item_tests, partner_text_tests and the record encode and decode tests exercise it.

use wuji_types::Oid;

/// A partner is the zone `zone`, or one open request of it when `request` names that request. `tip` is the commit
/// merged in: the zone's tip for a zone partner; for a request partner, the request branch's tip, or the zone's tip
/// when the request has joined or gone, holds its own work, or holds a commit whose trailers cannot be read
/// (SPEC-join WO-join-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPartner {
    pub zone: String,
    pub request: Option<String>,
    pub tip: Oid,
}
