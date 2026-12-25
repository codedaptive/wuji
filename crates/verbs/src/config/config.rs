use std::collections::BTreeMap;

use wuji_types::{EvidenceRule, HotfixRule, MergeRules, JOIN_WAIT_DEFAULT};

use super::{FormatterConfig, ZoneConfig};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub origin_branch: String,
    pub integration_branch: String,
    pub remote: String,
    pub zones: BTreeMap<String, ZoneConfig>,
    pub root_files: Vec<String>,
    pub build_dirs: Vec<String>,
    pub cap_bytes: u64,
    pub floor_bytes: u64,
    pub formatter: Option<FormatterConfig>,
    pub evidence: Option<EvidenceRule>,
    pub hotfix: Option<HotfixRule>,
    pub save_refuse: Option<Vec<String>>,
    pub receipts: Option<Vec<String>>,
    pub moot: Option<bool>,
    pub join_wait_seconds: Option<u64>,
    pub merge: MergeRules,
}

impl Config {
    pub fn join_wait(&self) -> std::time::Duration {
        self.join_wait_seconds.map(std::time::Duration::from_secs).unwrap_or(JOIN_WAIT_DEFAULT)
    }

    pub fn merge_rules(&self) -> MergeRules {
        let mut rules = self.merge.clone();
        super::with_receipts(self, |receipts| {
            rules.union_tables.retain(|path, _| !(receipts.0)(std::path::Path::new(path)));
        });
        rules
    }
}
