// codechi:test zit
//! zone_merge_paths: a zone's paths, then each partner zone's in order, then the root files, each path once; the
//! first of the zone and its partners not in the config named as the refusal.

use std::collections::BTreeMap;

use super::zone_merge_paths;
use verbs::config::{Config, ZoneConfig};

fn config() -> Config {
    let zone = |paths: &[&str]| ZoneConfig { paths: paths.iter().map(ToString::to_string).collect() };
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([
            ("core".to_string(), zone(&["src/core", "Cargo.toml"])),
            ("web".to_string(), zone(&["web", "shared"])),
            ("docs".to_string(), zone(&["docs", "shared"])),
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

/// A row: its name, the zone, its partners, the paths or the zone named as unknown.
type Row<'a> = (&'a str, &'a str, &'a [&'a str], Result<&'a [&'a str], &'a str>);

#[test]
fn zone_merge_paths_cases() {
    let rows: Vec<Row> = vec![
        ("no partners", "web", &[], Ok(&["web", "shared", "Cargo.toml", "Makefile"])),
        ("one partner", "core", &["web"], Ok(&["src/core", "Cargo.toml", "web", "shared", "Makefile"])),
        (
            "partners in the order given, a shared path once",
            "core",
            &["docs", "web"],
            Ok(&["src/core", "Cargo.toml", "docs", "shared", "web", "Makefile"]),
        ),
        ("an unknown zone", "api", &["web"], Err("api")),
        ("the first unknown partner", "core", &["web", "api", "cli"], Err("api")),
    ];
    for (name, zone, partners, expected) in rows {
        let partners: Vec<String> = partners.iter().map(ToString::to_string).collect();
        let expected =
            expected.map(|paths| paths.iter().map(ToString::to_string).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(zone_merge_paths(&config(), zone, &partners), expected, "row {name}");
    }
}
