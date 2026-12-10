//! PartnerName: a partner named before its side is read. A declaration only; tests/partner_base's partner_side.rs
//! exercises it through partner_side and join_on_base_with_settling.

/// The zone `zone`, or, when `request` is Some, that open request of the zone (its branch is
/// `refs/heads/req/<zone>/<request>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnerName {
    pub zone: String,
    pub request: Option<String>,
}
