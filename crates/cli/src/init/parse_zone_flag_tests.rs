// codechi:test zut

use std::collections::BTreeMap;

use super::parse_zone_flag;
use crate::config::ZoneConfig;

fn paths(items: &[&str]) -> ZoneConfig {
    ZoneConfig { paths: items.iter().map(|p| p.to_string()).collect() }
}

#[test]
fn the_paths_are_kept_in_order() {
    let rows: [(&str, &[&str]); 5] = [
        ("cli=crates/cli", &["crates/cli"]),
        ("cli=src,Cargo.toml,a/b", &["src", "Cargo.toml", "a/b"]),
        ("cli=a=b", &["a=b"]),
        ("cli=.", &["."]),
        ("cli=", &[]),
    ];
    for (value, expected) in rows {
        let mut zones = BTreeMap::new();
        assert_eq!(parse_zone_flag(&mut zones, value, "--zone"), Ok(()), "{value}");
        assert_eq!(zones, BTreeMap::from([("cli".to_string(), paths(expected))]), "{value}");
    }
}

#[test]
fn no_equals_sign_is_refused() {
    let mut zones = BTreeMap::new();
    assert_eq!(parse_zone_flag(&mut zones, "cli", "--zone"), Err("--zone needs <zone>=[<path>[,<path>...]], not \"cli\"".to_string()));
    assert!(zones.is_empty());
}

#[test]
fn no_zone_name_is_refused() {
    for (label, reason) in [
        ("--zone", "--zone \"=src\" has no zone name"),
        ("zone set", "zone set \"=src\" has no zone name"),
    ] {
        assert_eq!(parse_zone_flag(&mut BTreeMap::new(), "=src", label), Err(reason.to_string()), "{label}");
    }
}

#[test]
fn an_empty_path_among_others_is_refused() {
    for value in ["cli=src,", "cli=a,,b", "cli=,a"] {
        let mut zones = BTreeMap::new();
        assert_eq!(parse_zone_flag(&mut zones, value, "--zone"), Err("--zone \"cli\" has an empty path".to_string()), "{value}");
        assert!(zones.is_empty(), "{value}");
    }
}

#[test]
fn a_zone_given_twice_is_refused() {
    let mut zones = BTreeMap::new();
    assert_eq!(parse_zone_flag(&mut zones, "cli=src", "--zone"), Ok(()));
    assert_eq!(parse_zone_flag(&mut zones, "cli=lib", "--zone"), Err("--zone \"cli\" is given twice".to_string()));
    assert_eq!(zones["cli"], paths(&["src"]));
}
