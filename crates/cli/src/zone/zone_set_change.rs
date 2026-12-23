#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSetChange {
    pub zone: String,
    pub added: bool,
    pub old_paths: Option<Vec<String>>,
    pub new_paths: Vec<String>,
    pub root_files: Option<(Vec<String>, Vec<String>)>,
}
