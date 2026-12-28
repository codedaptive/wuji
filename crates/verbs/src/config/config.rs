use std::collections::BTreeMap;

use wuji_types::{JsonValue, MergeRules};

use super::{FormatterConfig, ZoneConfig};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub origin_branch: Option<String>,
    pub integration_branch: Option<String>,
    pub remote: Option<String>,
    pub zones: BTreeMap<String, ZoneConfig>,
    pub root_files: Vec<String>,
    pub build_dirs: Vec<String>,
    pub cap_bytes: u64,
    pub floor_bytes: u64,
    pub formatter: Option<FormatterConfig>,
    pub evidence: Option<JsonValue>,
    pub save_refuse: Option<Vec<String>>,
    pub receipts: Option<Vec<String>>,
    pub moot: Option<bool>,
    pub join_wait_seconds: Option<u64>,
    pub checkpoint_remote: Option<String>,
    pub merge: MergeRules,
}
