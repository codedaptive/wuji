use wuji_types::Oid;

/// The request `request` of zone `zone`, joining onto that zone's tip `zone_tip`: a partner side holding a commit
/// with this request's Wuji-Request and Wuji-Zone trailers, among those `zone_tip` does not hold, is read as its
/// zone's tip instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joining {
    pub zone: String,
    pub request: String,
    pub zone_tip: Oid,
}
