// codechi:test zit
//! parse_zone_flag: one zone with its paths in order, none after a bare `=`; no `=`, no name, an empty path among
//! others or a repeat refused.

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
        assert_eq!(parse_zone_flag(&mut zones, value), Ok(()), "{value}");
        assert_eq!(zones, BTreeMap::from([("cli".to_string(), paths(expected))]), "{value}");
    }
}

#[test]
fn no_equals_sign_is_refused() {
    let mut zones = BTreeMap::new();
    assert_eq!(parse_zone_flag(&mut zones, "cli"), Err("--zone needs <zone>=[<path>[,<path>...]], not \"cli\"".to_string()));
    assert!(zones.is_empty());
}

#[test]
fn no_zone_name_is_refused() {
    assert_eq!(parse_zone_flag(&mut BTreeMap::new(), "=src"), Err("--zone \"=src\" has no zone name".to_string()));
}

#[test]
fn an_empty_path_among_others_is_refused() {
    for value in ["cli=src,", "cli=a,,b", "cli=,a"] {
        let mut zones = BTreeMap::new();
        assert_eq!(parse_zone_flag(&mut zones, value), Err("--zone \"cli\" has an empty path".to_string()), "{value}");
        assert!(zones.is_empty(), "{value}");
    }
}

#[test]
fn a_zone_given_twice_is_refused() {
    let mut zones = BTreeMap::new();
    assert_eq!(parse_zone_flag(&mut zones, "cli=src"), Ok(()));
    assert_eq!(parse_zone_flag(&mut zones, "cli=lib"), Err("--zone \"cli\" is given twice".to_string()));
    assert_eq!(zones["cli"], paths(&["src"]));
}
