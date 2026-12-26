use std::collections::BTreeMap;

use wuji_types::{MergeRules, DEFAULT_BUILD_DIR, DEFAULT_FLOOR_BYTES, DEFAULT_SIZE_CAP};

use super::Config;

pub fn default_config() -> Config {
    Config {
        origin_branch: None,
        integration_branch: None,
        remote: None,
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: vec![DEFAULT_BUILD_DIR.to_string()],
        cap_bytes: DEFAULT_SIZE_CAP,
        floor_bytes: DEFAULT_FLOOR_BYTES,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: MergeRules::default(),
    }
}
