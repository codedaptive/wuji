// codechi:test zut

use std::collections::BTreeMap;

use super::{decide_zone_set, ZoneSetArgs, ZoneSetChange, ZoneSetDecision};
use verbs::config::{Config, FormatterConfig, ZoneConfig};

fn paths(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

fn config(core: &[&str], root_files: &[&str], extra: Option<(&str, &[&str])>) -> Config {
    let mut zones = BTreeMap::from([
        ("alpha".to_string(), ZoneConfig { paths: paths(&["other"]) }),
        ("core".to_string(), ZoneConfig { paths: paths(core) }),
    ]);
    if let Some((zone, zone_paths)) = extra {
        zones.insert(zone.to_string(), ZoneConfig { paths: paths(zone_paths) });
    }
    Config {
        origin_branch: Some("main".into()),
        integration_branch: Some("integration".into()),
        remote: Some("origin".into()),
        zones,
        root_files: paths(root_files),
        build_dirs: paths(&["target/", "build/"]),
        cap_bytes: 42,
        floor_bytes: 7,
        formatter: Some(FormatterConfig { command: paths(&["fmt"]), timeout_seconds: 30 }),
        evidence: None,
        hotfix: None,
        save_refuse: Some(paths(&["*.tmp"])),
        receipts: Some(paths(&["receipts/**"])),
        moot: Some(true),
        join_wait_seconds: Some(90),
        checkpoint_remote: None,
        merge: Default::default(),
    }
}

fn args(zone: &str, zone_paths: &[&str], root_files: Option<&[&str]>, add: bool) -> ZoneSetArgs {
    ZoneSetArgs {
        zone: zone.into(),
        paths: paths(zone_paths),
        root_files: root_files.map(paths),
        add,
    }
}

fn change(zone: &str, added: bool, old: Option<&[&str]>, new: &[&str], root_files: Option<(&[&str], &[&str])>) -> ZoneSetChange {
    ZoneSetChange {
        zone: zone.into(),
        added,
        old_paths: old.map(paths),
        new_paths: paths(new),
        root_files: root_files.map(|(before, after)| (paths(before), paths(after))),
    }
}

#[test]
fn decide_zone_set_cases() {
    let rows = [
        (
            "set",
            args("core", &["lib", "tools"], None, false),
            ZoneSetDecision::Write {
                config: Box::new(config(&["lib", "tools"], &["root.txt"], None)),
                change: change("core", false, Some(&["src", "sub"]), &["lib", "tools"], None),
            },
        ),
        (
            "already set",
            args("core", &["src", "sub"], None, false),
            ZoneSetDecision::AlreadySet(change("core", false, Some(&["src", "sub"]), &["src", "sub"], None)),
        ),
        (
            "already set with equal root files",
            args("core", &["src", "sub"], Some(&["root.txt"]), false),
            ZoneSetDecision::AlreadySet(change("core", false, Some(&["src", "sub"]), &["src", "sub"], Some((&["root.txt"], &["root.txt"])))),
        ),
        (
            "root files changed",
            args("core", &["src", "sub"], Some(&["one", "two"]), false),
            ZoneSetDecision::Write {
                config: Box::new(config(&["src", "sub"], &["one", "two"], None)),
                change: change("core", false, Some(&["src", "sub"]), &["src", "sub"], Some((&["root.txt"], &["one", "two"]))),
            },
        ),
        ("unknown without add", args("missing", &["lib"], None, false), ZoneSetDecision::Unknown),
        (
            "add unknown",
            args("new", &["lib"], None, true),
            ZoneSetDecision::Write {
                config: Box::new(config(&["src", "sub"], &["root.txt"], Some(("new", &["lib"])))),
                change: change("new", true, None, &["lib"], None),
            },
        ),
        ("bad slash name", args("bad/name", &["lib"], None, true), ZoneSetDecision::BadName),
        ("bad dot name", args("..", &["lib"], None, true), ZoneSetDecision::BadName),
        (
            "add listed zone",
            args("core", &["lib"], None, true),
            ZoneSetDecision::Write {
                config: Box::new(config(&["lib"], &["root.txt"], None)),
                change: change("core", false, Some(&["src", "sub"]), &["lib"], None),
            },
        ),
    ];
    for (name, input, expected) in rows {
        let actual = decide_zone_set(&config(&["src", "sub"], &["root.txt"], None), &input);
        assert_eq!(actual, expected, "{name}");
    }
}
