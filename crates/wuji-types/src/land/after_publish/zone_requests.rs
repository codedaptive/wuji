use crate::OpenRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneRequests {
    pub zone: String,
    pub requests: Vec<OpenRequest>,
}
