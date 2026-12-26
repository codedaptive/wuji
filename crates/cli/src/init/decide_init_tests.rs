// codechi:test rit

use std::collections::BTreeMap;

use super::{decide_init, InitDecision};
use wuji_types::{EvidenceRule, HotfixRule};

use verbs::config::{Config, FormatterConfig, ZoneConfig};

fn config() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([("cli".to_string(), ZoneConfig { paths: vec!["crates/cli".to_string()] })]),
        root_files: vec!["Cargo.toml".to_string()],
        build_dirs: vec!["target".to_string()],
        cap_bytes: 100,
        floor_bytes: 200,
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

fn keys(items: &[&str]) -> Vec<String> {
    items.iter().map(|k| k.to_string()).collect()
}

#[test]
fn no_config_is_write() {
    assert_eq!(decide_init(None, &config(), false), InitDecision::Write);
    assert_eq!(decide_init(None, &config(), true), InitDecision::Write);
}

#[test]
fn the_same_values_are_already_done_with_or_without_replace() {
    assert_eq!(decide_init(Some(&config()), &config(), false), InitDecision::AlreadyDone);
    assert_eq!(decide_init(Some(&config()), &config(), true), InitDecision::AlreadyDone);
}

#[test]
fn other_values_are_refused_naming_the_key() {
    let wanted = Config { remote: Some("upstream".to_string()), ..config() };
    assert_eq!(decide_init(Some(&config()), &wanted, false), InitDecision::Refused { keys: keys(&["remote"]) });
}

#[test]
fn the_hotfix_list_is_a_key_of_its_own() {
    let rule = Some(EvidenceRule { land: vec!["approval".to_string()], publish: Vec::new() });
    let review = Some(HotfixRule { names: vec!["review".to_string()] });
    let old = Config { evidence: rule.clone(), hotfix: review, ..config() };
    let rows = [
        (old.hotfix.clone(), InitDecision::AlreadyDone),
        (None, InitDecision::Refused { keys: keys(&["hotfix"]) }),
        (Some(HotfixRule { names: Vec::new() }), InitDecision::Refused { keys: keys(&["hotfix"]) }),
        (Some(HotfixRule { names: vec!["proof".to_string()] }), InitDecision::Refused { keys: keys(&["hotfix"]) }),
    ];
    for (hotfix, expected) in rows {
        let wanted = Config { evidence: rule.clone(), hotfix: hotfix.clone(), ..config() };
        assert_eq!(decide_init(Some(&old), &wanted, false), expected, "{hotfix:?}");
    }
}

#[test]
fn a_differing_receipts_list_is_named() {
    let old = Config { receipts: Some(keys(&["*.receipt"])), ..config() };
    let unset = Config { receipts: None, ..config() };
    let empty = Config { receipts: Some(Vec::new()), ..config() };
    let other = Config { receipts: Some(keys(&["other"])), ..config() };
    let refused = InitDecision::Refused { keys: keys(&["receipts"]) };
    let replaced = InitDecision::Replace { keys: keys(&["receipts"]) };
    let rows = [
        (&old, &old, false, InitDecision::AlreadyDone),
        (&old, &other, false, refused.clone()),
        (&old, &other, true, replaced.clone()),
        (&unset, &empty, false, refused),
        (&empty, &unset, true, replaced),
    ];
    for (existing, wanted, replace, expected) in rows {
        assert_eq!(decide_init(Some(existing), wanted, replace), expected, "{:?} {replace}", wanted.receipts);
    }
}

#[test]
fn a_differing_moot_key_is_named() {
    let refused = InitDecision::Refused { keys: keys(&["moot"]) };
    let replaced = InitDecision::Replace { keys: keys(&["moot"]) };
    let rows = [
        (None, None, "origin", false, InitDecision::AlreadyDone),
        (Some(true), Some(true), "origin", false, InitDecision::AlreadyDone),
        (None, Some(false), "origin", false, InitDecision::Write),
        (Some(false), Some(false), "origin", false, InitDecision::AlreadyDone),
        (Some(true), Some(false), "origin", false, refused.clone()),
        (Some(true), Some(false), "origin", true, replaced),
        (None, Some(true), "origin", false, refused.clone()),
        (Some(false), Some(true), "origin", false, refused),
        (None, Some(false), "upstream", false, InitDecision::Refused { keys: keys(&["remote"]) }),
    ];
    for (old, moot, remote, replace, expected) in rows {
        let existing = Config { moot: old, ..config() };
        let wanted = Config { moot, remote: Some(remote.to_string()), ..config() };
        assert_eq!(decide_init(Some(&existing), &wanted, replace), expected, "{old:?} to {moot:?} {remote} {replace}");
    }
}

#[test]
fn checkpoint_remote_changes_follow_init_replacement_rules() {
    let rows = [
        (None, None, false, InitDecision::AlreadyDone),
        (None, Some("cloud"), false, InitDecision::Write),
        (Some("cloud"), Some("cloud"), false, InitDecision::AlreadyDone),
        (Some("cloud"), Some("backup"), false, InitDecision::Refused { keys: keys(&["checkpoint_remote"]) }),
        (Some("cloud"), Some("backup"), true, InitDecision::Replace { keys: keys(&["checkpoint_remote"]) }),
    ];
    for (old, new, replace, expected) in rows {
        let existing = Config { checkpoint_remote: old.map(str::to_string), ..config() };
        let wanted = Config { checkpoint_remote: new.map(str::to_string), ..config() };
        assert_eq!(decide_init(Some(&existing), &wanted, replace), expected, "{old:?} {new:?} {replace}");
    }
}

#[test]
fn a_landing_name_differs_only_when_one_is_held() {
    let with = |key: &str, value: Option<&str>| {
        let (value, mut config) = (value.map(str::to_string), config());
        match key {
            "origin_branch" => config.origin_branch = value,
            "integration_branch" => config.integration_branch = value,
            _ => config.remote = value,
        }
        config
    };
    for key in ["origin_branch", "integration_branch", "remote"] {
        let rows = [
            (None, None, false, InitDecision::AlreadyDone),
            (None, Some("new"), false, InitDecision::Write),
            (Some("held"), Some("held"), false, InitDecision::AlreadyDone),
            (Some("held"), Some("new"), false, InitDecision::Refused { keys: keys(&[key]) }),
            (Some("held"), Some("new"), true, InitDecision::Replace { keys: keys(&[key]) }),
        ];
        for (held, wanted, replace, expected) in rows {
            let decision = decide_init(Some(&with(key, held)), &with(key, wanted), replace);
            assert_eq!(decision, expected, "{key} {held:?} {wanted:?} {replace}");
        }
    }
}

#[test]
fn other_values_with_replace_are_replaced_naming_the_key() {
    let wanted = Config { cap_bytes: 101, ..config() };
    assert_eq!(decide_init(Some(&config()), &wanted, true), InitDecision::Replace { keys: keys(&["cap_bytes"]) });
}

#[test]
fn every_key_differing_is_named_in_config_order() {
    let wanted = Config {
        origin_branch: Some("trunk".to_string()),
        integration_branch: Some("int".to_string()),
        remote: Some("up".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: vec![".build".to_string()],
        cap_bytes: 1,
        floor_bytes: 2,
        formatter: Some(FormatterConfig { command: vec!["fmt".to_string()], timeout_seconds: 9 }),
        evidence: Some(EvidenceRule { land: Vec::new(), publish: Vec::new() }),
        hotfix: Some(HotfixRule { names: Vec::new() }),
        save_refuse: Some(Vec::new()),
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    };
    assert_eq!(
        decide_init(Some(&config()), &wanted, false),
        InitDecision::Refused {
            keys: keys(&[
                "origin_branch", "integration_branch", "remote", "zones", "root_files", "build_dirs", "cap_bytes",
                "floor_bytes", "formatter", "evidence", "hotfix", "save_refuse",
            ])
        }
    );
}

#[test]
fn a_zone_path_differing_names_zones() {
    let mut wanted = config();
    wanted.zones.insert("cli".to_string(), ZoneConfig { paths: vec!["crates/cli".to_string(), "x".to_string()] });
    wanted.floor_bytes = 7;
    assert_eq!(
        decide_init(Some(&config()), &wanted, true),
        InitDecision::Replace { keys: keys(&["zones", "floor_bytes"]) }
    );
}
