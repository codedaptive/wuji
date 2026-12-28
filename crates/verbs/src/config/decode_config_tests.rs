// codechi:test rit

use std::collections::BTreeMap;

use wuji_types::JsonValue;

use super::{decode_config, encode_config, Config, ConfigError, FormatterConfig, ZoneConfig};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

pub(super) fn reason(text: &str) -> String {
    match decode_config(text) {
        Err(ConfigError { reason }) => reason,
        Ok(config) => panic!("{text:?} gave {config:?}"),
    }
}

pub(super) fn with(key: &str, value: &str) -> String {
    let mut members = vec![
        ("origin_branch", r#""main""#),
        ("integration_branch", r#""integration""#),
        ("remote", r#""origin""#),
        ("zones", r#"{"a":{"paths":["x"]}}"#),
        ("root_files", "[]"),
        ("build_dirs", r#"["target"]"#),
        ("cap_bytes", "10"),
        ("floor_bytes", "0"),
        ("formatter", "null"),
    ];
    for member in &mut members {
        if member.0 == key {
            member.1 = value;
        }
    }
    let body: Vec<String> = members.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
    format!("{{{}}}", body.join(","))
}

fn configs() -> Vec<Config> {
    let base = Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 0,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    };
    let mut full = base.clone();
    full.origin_branch = Some("trunk/ü \"q\"".to_string());
    full.zones.insert("b".to_string(), ZoneConfig { paths: strings(&["b/1", "b/2"]) });
    full.zones.insert("a".to_string(), ZoneConfig { paths: Vec::new() });
    full.root_files = strings(&["Cargo.toml", "", "tab\there"]);
    full.build_dirs = strings(&["target", "build"]);
    full.cap_bytes = u64::MAX;
    full.floor_bytes = 5368709120;
    full.formatter = Some(FormatterConfig { command: strings(&["fmt"]), timeout_seconds: 0 });
    full.evidence = Some(JsonValue::Bool(true));
    full.save_refuse = Some(strings(&["**/.env", "a b"]));
    full.receipts = Some(strings(&["validation/jin/**", "*.r"]));
    full.moot = Some(true);
    full.join_wait_seconds = Some(17);
    let mut other = base.clone();
    other.remote = Some("up\\stream".to_string());
    other.formatter = Some(FormatterConfig { command: strings(&["a", "-b", "c d"]), timeout_seconds: 600 });
    other.evidence = Some(JsonValue::Null);
    other.save_refuse = Some(Vec::new());
    other.receipts = Some(Vec::new());
    other.moot = Some(false);
    let mut patterns_only = base.clone();
    patterns_only.save_refuse = Some(strings(&["*.key"]));
    let mut receipts_only = base.clone();
    receipts_only.receipts = Some(strings(&["*.r"]));
    let mut remote_only = base.clone();
    remote_only.origin_branch = None;
    remote_only.integration_branch = None;
    let mut unnamed = remote_only.clone();
    unnamed.remote = None;
    vec![base, full, other, patterns_only, receipts_only, remote_only, unnamed]
}

#[test]
fn round_trip_returns_each_config() {
    for config in configs() {
        assert_eq!(decode_config(&encode_config(&config)), Ok(config));
    }
}

#[test]
fn keys_in_any_order_with_whitespace() {
    let text = " {\n \"formatter\" : { \"timeout_seconds\" : 3 , \"command\" : [ \"f\" ] } , \"floor_bytes\":1,\
                \"cap_bytes\":2,\"build_dirs\":[],\"root_files\":[\"r\"],\"zones\":{\"z\":{\"paths\":[\"p\"]}},\
                \"remote\":\"o\",\"integration_branch\":\"i\",\"origin_branch\":\"m\"}\n";
    let config = decode_config(text).map_err(|e| e.reason);
    let mut zones = BTreeMap::new();
    zones.insert("z".to_string(), ZoneConfig { paths: strings(&["p"]) });
    assert_eq!(
        config,
        Ok(Config {
            origin_branch: Some("m".to_string()),
            integration_branch: Some("i".to_string()),
            remote: Some("o".to_string()),
            zones,
            root_files: strings(&["r"]),
            build_dirs: Vec::new(),
            cap_bytes: 2,
            floor_bytes: 1,
            formatter: Some(FormatterConfig { command: strings(&["f"]), timeout_seconds: 3 }),
            evidence: None,
            save_refuse: None,
            receipts: None,
            moot: None,
            join_wait_seconds: None,
            checkpoint_remote: None,
            merge: Default::default(),
        })
    );
}

#[test]
fn evidence_accepts_every_json_kind_but_not_unknown_config_keys() {
    let rows = [
        ("null", JsonValue::Null),
        ("false", JsonValue::Bool(false)),
        ("42", JsonValue::Number(42)),
        ("-1", JsonValue::OtherNumber("-1".into())),
        ("1.5", JsonValue::OtherNumber("1.5".into())),
        (r#""text""#, JsonValue::String("text".into())),
        ("[null,1]", JsonValue::Array(vec![JsonValue::Null, JsonValue::Number(1)])),
        (
            r#"{"land":["approval"],"publish":[],"hotfix":["review"]}"#,
            JsonValue::Object(vec![
                ("land".into(), JsonValue::Array(vec![JsonValue::String("approval".into())])),
                ("publish".into(), JsonValue::Array(vec![])),
                ("hotfix".into(), JsonValue::Array(vec![JsonValue::String("review".into())])),
            ]),
        ),
    ];
    for (value, expected) in rows {
        let text = with("formatter", &format!(r#"null,"evidence":{value}"#));
        assert_eq!(decode_config(&text).map(|c| c.evidence), Ok(Some(expected)), "{value}");
    }
    assert_eq!(reason(&with("formatter", r#"null,"evidence":null,"extra":1"#)), "unknown key \"extra\" in the config");
}

#[test]
fn a_config_without_evidence_or_save_refuse_has_neither() {
    let config = decode_config(&with("", "")).map_err(|e| e.reason);
    assert_eq!(config.as_ref().map(|c| (c.evidence.clone(), c.save_refuse.clone())), Ok((None, None)));
}

#[test]
fn origin_integration_and_remote_are_optional() {
    let rest = r#""zones":{},"root_files":[],"build_dirs":[],"cap_bytes":10,"floor_bytes":0,"formatter":null}"#;
    let name = |value: &str| Some(value.to_string());
    let rows = [
        ("{", (None, None, None)),
        (r#"{"origin_branch":"m","#, (name("m"), None, None)),
        (r#"{"integration_branch":"i","#, (None, name("i"), None)),
        (r#"{"remote":"o","#, (None, None, name("o"))),
    ];
    for (start, expected) in rows {
        let decoded = decode_config(&format!("{start}{rest}"))
            .map(|c| (c.origin_branch, c.integration_branch, c.remote))
            .map_err(|e| e.reason);
        assert_eq!(decoded, Ok(expected), "{start}");
    }
}

#[test]
fn save_refuse_refusals() {
    assert_eq!(reason(&with("formatter", r#"null,"save_refuse":null"#)), "save_refuse is not an array of strings");
    assert_eq!(reason(&with("formatter", r#"null,"save_refuse":[1]"#)), "save_refuse item 0 is not a string");
}

#[test]
fn receipts_absent_listed_empty_or_refused() {
    let rows = [
        ("null", Ok::<_, String>(None)),
        (r#"null,"receipts":["validation/jin/**","*.r"]"#, Ok(Some(strings(&["validation/jin/**", "*.r"])))),
        (r#"null,"receipts":[]"#, Ok(Some(Vec::new()))),
        (r#"null,"receipts":["a",1]"#, Err("receipts item 1 is not a string".to_string())),
    ];
    for (formatter, expected) in rows {
        let decoded = decode_config(&with("formatter", formatter)).map(|c| c.receipts).map_err(|e| e.reason);
        assert_eq!(decoded, expected, "{formatter}");
    }
}

#[test]
fn moot_absent_true_false_or_refused() {
    let rows = [
        ("null", Ok::<_, String>(None)),
        (r#"null,"moot":true"#, Ok(Some(true))),
        (r#"null,"moot":false"#, Ok(Some(false))),
        (r#"null,"moot":"true""#, Err("moot is not a boolean".to_string())),
        (r#"null,"moot":null"#, Err("moot is not a boolean".to_string())),
    ];
    for (formatter, expected) in rows {
        let decoded = decode_config(&with("formatter", formatter)).map(|c| c.moot).map_err(|e| e.reason);
        assert_eq!(decoded, expected, "{formatter}");
    }
}

#[test]
fn the_valid_text_of_the_refusal_tests_decodes() {
    assert!(decode_config(&with("", "")).is_ok());
}

#[test]
fn top_level_shape_refusals() {
    assert_eq!(reason("[]"), "the config is not an object");
    assert_eq!(reason(r#"{"remote":"o","remote":"p"}"#), "key \"remote\" appears twice in the config");
    assert_eq!(reason(&with("remote", r#""o","extra":1"#)), "unknown key \"extra\" in the config");
    assert_eq!(reason(r#"{"origin_branch":"m"}"#), "missing key \"zones\"");
    assert_eq!(reason(&with("formatter", "null}")), "unexpected '}' at byte 195 after the value");
    assert_eq!(reason(r#"{"origin_branch":"main","zones":{"a":{"paths":["x""#), "the text ends before the config is complete");
    assert_eq!(reason(&with("cap_bytes", "true")), "cap_bytes is not a number");
}

#[test]
fn checkpoint_remote_is_optional_and_must_be_a_string() {
    let rows = [
        ("null", Ok(None)),
        (r#"null,"checkpoint_remote":"cloud""#, Ok(Some("cloud".to_string()))),
        (r#"null,"checkpoint_remote":7"#, Err("checkpoint_remote is not a string".to_string())),
        (r#"null,"checkpoint_remote":"""#, Err("checkpoint_remote is empty; it must name something".to_string())),
        (r#"null,"checkpoint_remote":"-x""#, Err("checkpoint_remote \"-x\" starts with -; it must name a remote".to_string())),
    ];
    for (formatter, expected) in rows {
        let answer = decode_config(&with("formatter", formatter)).map(|config| config.checkpoint_remote).map_err(|error| error.reason);
        assert_eq!(answer, expected, "{formatter}");
    }
}

#[test]
fn name_refusals() {
    assert_eq!(reason(&with("origin_branch", r#""""#)), "origin_branch is empty; it must name something");
    assert_eq!(reason(&with("integration_branch", "null")), "integration_branch is not a string");
    assert_eq!(reason(&with("remote", "[]")), "remote is not a string");
}

#[test]
fn zone_refusals() {
    assert_eq!(reason(&with("zones", "[]")), "zones is not an object");
    assert_eq!(reason(&with("zones", r#"{"a":{"paths":[]},"a":{"paths":[]}}"#)), "zone \"a\" appears twice in zones");
    assert_eq!(reason(&with("zones", r#"{"a":["x"]}"#)), "zones.a is not an object");
    assert_eq!(reason(&with("zones", r#"{"a":{"paths":[],"owner":"x"}}"#)), "unknown key \"owner\" in zones.a");
    assert_eq!(reason(&with("zones", r#"{"a":{}}"#)), "missing key \"zones.a.paths\"");
    assert_eq!(reason(&with("zones", r#"{"a":{"paths":"x"}}"#)), "zones.a.paths is not an array of strings");
    assert_eq!(reason(&with("zones", r#"{"a":{"paths":["x",1]}}"#)), "zones.a.paths item 1 is not a string");
}

#[test]
fn list_and_number_refusals() {
    assert_eq!(reason(&with("root_files", r#""Cargo.toml""#)), "root_files is not an array of strings");
    assert_eq!(reason(&with("build_dirs", "[null]")), "build_dirs item 0 is not a string");
    assert_eq!(reason(&with("cap_bytes", r#""10""#)), "cap_bytes is not a number");
    assert_eq!(reason(&with("floor_bytes", "null")), "floor_bytes is not a number");
}

#[test]
fn formatter_refusals() {
    assert_eq!(reason(&with("formatter", r#"["f"]"#)), "formatter is neither null nor an object");
    assert_eq!(reason(&with("formatter", r#"{"command":[],"timeout_seconds":1}"#)), "formatter.command is empty; it must name the formatter's program");
    assert_eq!(reason(&with("formatter", r#"{"command":["f"]}"#)), "missing key \"formatter.timeout_seconds\"");
    assert_eq!(reason(&with("formatter", r#"{"command":["f"],"timeout_seconds":1,"env":[]}"#)), "unknown key \"env\" in formatter");
    assert_eq!(reason(&with("formatter", r#"{"command":"f","timeout_seconds":1}"#)), "formatter.command is not an array of strings");
}

#[test]
fn union_tables_round_trip_and_reject_bad_rules() {
    let bare = with("remote", r#""origin""#);
    let add = |value: &str| format!("{},\"merge\":{value}}}", &bare[..bare.len()-1]);
    let config = decode_config(&add(r#"{"union_tables":{"jin.toml":"check","ci/jobs.toml":"job"}}"#)).unwrap();
    assert_eq!(config.merge.union_tables["jin.toml"], "check");
    assert_eq!(decode_config(&encode_config(&config)), Ok(config));
    for invalid in [
        r#"{"union_tables":[]}"#, r#"{"union_tables":{"../jin.toml":"check"}}"#,
        r#"{"union_tables":{"x":"job","x":"other"}}"#, r#"{"union_tables":{"x":false}}"#,
        r#"{"union_tables":{"x":""}}"#, r#"{"unknown":{}}"#,
    ] {
        assert!(decode_config(&add(invalid)).is_err(), "{invalid}");
    }
}

#[test]
fn join_wait_defaults_to_ten_minutes_and_accepts_zero_or_whole_seconds() {
    use std::time::Duration;
    assert_eq!(decode_config(&with("", "")).unwrap().join_wait(), Duration::from_secs(600));
    for seconds in [0, 23, u64::MAX] {
        let text = with("formatter", &format!(r#"null,"join_wait_seconds":{seconds}"#));
        assert_eq!(decode_config(&text).unwrap().join_wait(), Duration::from_secs(seconds));
    }
    assert_eq!(reason(&with("formatter", r#"null,"join_wait_seconds":"3""#)), "join_wait_seconds is not a number");
}
