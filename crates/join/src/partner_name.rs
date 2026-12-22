/// The zone `zone`, or, when `request` is Some, that open request of the zone (its branch is
/// `refs/heads/req/<zone>/<request>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnerName {
    pub zone: String,
    pub request: Option<String>,
}
