// codechi:test zit
//! zone_folder_paths: None for a zone the config does not name; a zone's paths, then the root files, a root file the
//! zone already lists kept at its first place only.
//! Unit test: folder/request_folder_paths is pure and used directly.

use std::collections::BTreeMap;

use super::zone_folder_paths;
use verbs::config::{Config, ZoneConfig};

fn config() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([
            ("core".to_string(), ZoneConfig { paths: vec!["src/core".to_string(), "Cargo.toml".to_string()] }),
            ("web".to_string(), ZoneConfig { paths: vec!["web".to_string()] }),
        ]),
        root_files: vec!["Cargo.toml".to_string(), "Makefile".to_string()],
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
    }
}

#[test]
fn a_zone_not_in_the_config_has_none() {
    assert_eq!(zone_folder_paths(&config(), "docs"), None);
}

#[test]
fn a_zone_has_its_paths_then_the_root_files() {
    assert_eq!(
        zone_folder_paths(&config(), "web"),
        Some(vec!["web".to_string(), "Cargo.toml".to_string(), "Makefile".to_string()])
    );
}

#[test]
fn a_root_file_the_zone_already_lists_is_not_repeated() {
    assert_eq!(
        zone_folder_paths(&config(), "core"),
        Some(vec!["src/core".to_string(), "Cargo.toml".to_string(), "Makefile".to_string()])
    );
}
