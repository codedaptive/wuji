use wuji_types::OpenRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneRequests {
    pub zone: String,
    pub requests: Vec<OpenRequest>,
}
