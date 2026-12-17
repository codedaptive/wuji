//! Wuji's settings for one repository.
//! Settings and their merge rules; decode_config_tests, encode_config_tests and protected_refs_tests exercise it.

use std::collections::BTreeMap;

use land::{EvidenceRule, HotfixRule};

use super::{FormatterConfig, ZoneConfig};

/// The three branch and remote names are non-empty; Wuji holds no default names. `zones` is keyed
/// by zone name. `cap_bytes` is the snapshot size cap, `floor_bytes` the free-disk floor; `formatter` None
/// means the team runs none. `evidence` None means no evidence rule is set (SPEC-land 10 has land and publish
/// refuse without one). `hotfix` is the evidence key's optional `hotfix` list (SPEC-land 11): None means no list,
/// and publish-hotfix refuses; it is None whenever `evidence` is. `save_refuse` None means no list is set (SPEC-cli
/// 02 names the default list for that case); Some(empty) is an explicit empty list. `receipts` holds the path
/// patterns whose conflicts settle to the onto side (SPEC-cli 01); None means no list is set and Some(empty) an
/// explicit empty list: either way no path settles. `moot` turns the MOOT-aware mode on (SPEC-cli 01): None means
/// the key is not written and reads as false; Some(false) is written `moot: false`.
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
    pub merge: gitio::MergeRules,
}

impl Config {
    pub fn join_wait(&self) -> std::time::Duration {
        self.join_wait_seconds.map(std::time::Duration::from_secs).unwrap_or(oplog::JOIN_WAIT_DEFAULT)
    }

    /// Receipt settlement owns matching paths, even when a union was also configured for that file.
    pub fn merge_rules(&self) -> gitio::MergeRules {
        let mut rules = self.merge.clone();
        super::with_receipts(self, |receipts| {
            rules.union_tables.retain(|path, _| !(receipts.0)(std::path::Path::new(path)));
        });
        rules
    }
}
