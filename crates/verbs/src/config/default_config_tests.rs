// codechi:test zut

use std::collections::BTreeMap;

use super::{default_config, Config};

#[test]
fn the_default_config_names_no_branch_and_holds_the_init_defaults() {
    assert_eq!(
        default_config(),
        Config {
            origin_branch: None,
            integration_branch: None,
            remote: None,
            zones: BTreeMap::new(),
            root_files: Vec::new(),
            build_dirs: vec!["target".to_string()],
            cap_bytes: 5_242_880,
            floor_bytes: 10_000_000_000,
            formatter: None,
            evidence: None,
            hotfix: None,
            save_refuse: None,
            receipts: None,
            moot: None,
            join_wait_seconds: None,
            checkpoint_remote: None,
            merge: Default::default(),
        }
    );
}
