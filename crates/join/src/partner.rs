//! Partner: a partner of a request base, a zone or one open request of a zone, and the tip of the side merged. A
//! declaration only; encode_join_state_tests and decode_join_state_tests exercise it inside a RequestBase.

use gitio::Oid;

/// A partner: the zone `zone` (its ref is `refs/heads/zone/<zone>`), or, when `request` is Some, that open request of
/// the zone (its branch is `refs/heads/req/<zone>/<request>`). `tip` is the side merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partner {
    pub zone: String,
    pub request: Option<String>,
    pub tip: Oid,
}
