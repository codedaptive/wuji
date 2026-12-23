#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSetArgs {
    pub zone: String,
    pub paths: Vec<String>,
    pub root_files: Option<Vec<String>>,
    pub add: bool,
}
