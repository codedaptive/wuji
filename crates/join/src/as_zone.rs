//! AsZone: a request partner read as its zone's tip. A declaration only; tests/partner_base's partner_side.rs
//! exercises it through join_on_base_with_settling.

/// Request `request` of zone `zone` was merged as the zone's tip, for `why`: `joined or gone`,
/// `holds this request's own work` or `holds a commit whose trailers cannot be read`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsZone {
    pub zone: String,
    pub request: String,
    pub why: String,
}
