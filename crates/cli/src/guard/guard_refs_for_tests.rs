// codechi:test rit
//! guard_refs_for: each of the config's three names lands in its own LandRefs field.

use std::collections::BTreeMap;

use wuji_types::LandRefs;

use super::guard_refs_for;
use verbs::config::Config;

#[test]
fn the_configs_branches_and_remote_each_in_their_field() {
    let config = Config {
        origin_branch: "release".to_string(),
        integration_branch: "develop".to_string(),
        remote: "upstream".to_string(),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 1,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    };
    assert_eq!(
        guard_refs_for(&config),
        LandRefs {
            origin_branch: "release".to_string(),
            integration_branch: "develop".to_string(),
            remote: "upstream".to_string(),
        }
    );
}
