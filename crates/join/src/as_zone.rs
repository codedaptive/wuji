/// Request `request` of zone `zone` was merged as the zone's tip, for `why`: `joined or gone`,
/// `holds this request's own work` or `holds a commit whose trailers cannot be read`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsZone {
    pub zone: String,
    pub request: String,
    pub why: String,
}
