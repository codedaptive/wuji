//! Joining: the request a partner side is read for. A declaration only; tests/partner_base's partner_side.rs
//! exercises it through partner_side.

use gitio::Oid;

/// The request `request` of zone `zone`, joining onto that zone's tip `zone_tip`: a partner side holding a commit
/// with this request's Wuji-Request and Wuji-Zone trailers, among those `zone_tip` does not hold, is read as its
/// zone's tip instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joining {
    pub zone: String,
    pub request: String,
    pub zone_tip: Oid,
}
