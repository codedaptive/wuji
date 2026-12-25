use wuji_types::Formatter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotSettings {
    pub formatter: Option<Formatter>,
    pub excludes: Vec<String>,
    pub cap_bytes: u64,
}
