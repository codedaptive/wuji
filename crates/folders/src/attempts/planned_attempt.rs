use wuji_types::FolderRecord;

/// Attempt `k` (from 1), on `branch` (the short name, `try/<zone>/<request>/<k>`), with the record its folder gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedAttempt {
    pub k: u32,
    pub branch: String,
    pub record: FolderRecord,
}
