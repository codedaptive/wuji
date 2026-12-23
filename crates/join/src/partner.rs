use wuji_types::Oid;

/// A partner: the zone `zone` (its ref is `refs/heads/zone/<zone>`), or, when `request` is Some, that open request of
/// the zone (its branch is `refs/heads/req/<zone>/<request>`). `tip` is the side merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partner {
    pub zone: String,
    pub request: Option<String>,
    pub tip: Oid,
}
