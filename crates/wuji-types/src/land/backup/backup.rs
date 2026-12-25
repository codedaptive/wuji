#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub pushed: Vec<String>,
    pub unchanged: Vec<String>,
}
