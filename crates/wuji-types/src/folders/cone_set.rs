#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConeSet {
    pub paths: Vec<String>,
    pub changed: bool,
}
