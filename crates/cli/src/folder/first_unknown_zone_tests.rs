//! first_unknown_zone: the first zone, in the order given, that the config does not name, or None.

use std::collections::BTreeMap;

use super::first_unknown_zone;
use crate::config::{Config, ZoneConfig};

#[test]
fn first_unknown_zone_cases() {
    // The config names core and web.
    let config = Config {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
        zones: BTreeMap::from([
            ("core".to_string(), ZoneConfig { paths: vec!["src".to_string()] }),
            ("web".to_string(), ZoneConfig { paths: vec!["web".to_string()] }),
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
        merge: Default::default(),
    };
    let rows: [(&[&str], Option<&str>); 4] = [
        (&[], None),
        (&["core", "web"], None),
        (&["nowhere", "elsewhere"], Some("nowhere")),
        (&["core", "web", "elsewhere"], Some("elsewhere")),
    ];
    for (zones, expected) in rows {
        assert_eq!(first_unknown_zone(&config, zones.iter().copied()), expected, "{zones:?}");
    }
}
