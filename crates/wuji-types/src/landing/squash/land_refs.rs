#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LandRefs {
    pub origin_branch: String,
    pub integration_branch: String,
    pub remote: String,
}
