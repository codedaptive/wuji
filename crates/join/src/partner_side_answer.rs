//! PartnerSide: the side read for one partner. A declaration only; decide_partner_side_tests covers each why, and
//! tests/partner_base's partner_side.rs exercises it through partner_side.

use gitio::Oid;

/// The tip merged for a partner. `as_zone` is None when it is the partner's own side (a zone partner's zone tip, or
/// a request partner's branch tip); when a request partner is read as its zone's tip instead, it says why:
/// `joined or gone`, `holds this request's own work` or `holds a commit whose trailers cannot be read`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnerSide {
    pub tip: Oid,
    pub as_zone: Option<String>,
}
