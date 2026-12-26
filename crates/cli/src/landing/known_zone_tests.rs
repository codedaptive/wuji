// codechi:test zit
//! known_zone: a zone the config names is Ok; any other word is refused, named, with the config's zones in name order.

use std::collections::BTreeMap;

use super::known_zone;
use verbs::config::{Config, ZoneConfig};

fn config() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([
            ("b".to_string(), ZoneConfig { paths: vec!["src/b".to_string()] }),
            ("a".to_string(), ZoneConfig { paths: vec!["src/a".to_string()] }),
        ]),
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
    }
}

#[test]
fn a_named_zone_is_ok_and_any_other_word_is_its_reason() {
    for (zone, expected) in [
        ("a", Ok(())),
        ("b", Ok(())),
        ("c", Err("unknown zone \"c\": the config names a, b")),
        ("A", Err("unknown zone \"A\": the config names a, b")),
    ] {
        assert_eq!(known_zone(zone, &config()), expected.map_err(str::to_string), "{zone:?}");
    }
}
