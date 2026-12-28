// codechi:test rit

use std::collections::BTreeMap;

use wuji_types::JsonValue;

use super::decode_config_tests::with;
use super::{decode_config, encode_config, Config, FormatterConfig, ZoneConfig};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn bare() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: strings(&["target"]),
        cap_bytes: 104857600,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        checkpoint_remote: None,
        merge: Default::default(),
    }
}

#[test]
fn a_config_without_zones_or_formatter() {
    assert_eq!(
        encode_config(&bare()),
        "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\
         \"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
         \"formatter\":null}\n"
    );
}

#[test]
fn origin_integration_and_remote_are_written_only_when_set() {
    let rest = "\"zones\":{},\"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
                \"formatter\":null}\n";
    let rows = [
        (None, None, None, "{"),
        (Some("main"), None, None, "{\"origin_branch\":\"main\","),
        (None, Some("next"), None, "{\"integration_branch\":\"next\","),
        (None, None, Some("up"), "{\"remote\":\"up\","),
        (Some("main"), None, Some("up"), "{\"origin_branch\":\"main\",\"remote\":\"up\","),
    ];
    for (origin, integration, remote, start) in rows {
        let mut config = bare();
        config.origin_branch = origin.map(str::to_string);
        config.integration_branch = integration.map(str::to_string);
        config.remote = remote.map(str::to_string);
        assert_eq!(encode_config(&config), format!("{start}{rest}"), "{origin:?} {integration:?} {remote:?}");
    }
}

#[test]
fn checkpoint_remote_is_written_only_when_set_after_join_wait() {
    let rows = [
        (None, "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\"formatter\":null,\"join_wait_seconds\":17}\n"),
        (Some("cloud"), "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\"formatter\":null,\"join_wait_seconds\":17,\"checkpoint_remote\":\"cloud\"}\n"),
    ];
    for (remote, expected) in rows {
        let mut config = bare();
        config.join_wait_seconds = Some(17);
        config.checkpoint_remote = remote.map(str::to_string);
        assert_eq!(encode_config(&config), expected, "{remote:?}");
    }
}

#[test]
fn zones_in_name_order_and_the_formatter_object() {
    let mut config = bare();
    config.zones.insert("web".to_string(), ZoneConfig { paths: strings(&["apps/web", "libs/ui"]) });
    config.zones.insert("api".to_string(), ZoneConfig { paths: strings(&["svc"]) });
    config.root_files = strings(&["Cargo.lock"]);
    config.formatter = Some(FormatterConfig { command: strings(&["cargo", "fmt"]), timeout_seconds: 30 });
    assert_eq!(
        encode_config(&config),
        "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
         \"zones\":{\"api\":{\"paths\":[\"svc\"]},\"web\":{\"paths\":[\"apps/web\",\"libs/ui\"]}},\
         \"root_files\":[\"Cargo.lock\"],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
         \"formatter\":{\"command\":[\"cargo\",\"fmt\"],\"timeout_seconds\":30}}\n"
    );
}

#[test]
fn evidence_and_save_refuse_follow_the_formatter() {
    let mut config = bare();
    config.evidence = Some(JsonValue::Null);
    config.save_refuse = Some(strings(&["**/.env", "*.pem"]));
    assert_eq!(
        encode_config(&config),
        "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\
         \"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
         \"formatter\":null,\"evidence\":null,\
         \"save_refuse\":[\"**/.env\",\"*.pem\"]}\n"
    );
}

#[test]
fn evidence_round_trips_without_interpreting_its_contents() {
    let rows = [
        (
            r#"{"outer":[{"inner":true}]}"#,
            JsonValue::Object(vec![(
                "outer".into(),
                JsonValue::Array(vec![JsonValue::Object(vec![("inner".into(), JsonValue::Bool(true))])]),
            )]),
        ),
        (
            r#"{"x":2,"x":1}"#,
            JsonValue::Object(vec![("x".into(), JsonValue::Number(2)), ("x".into(), JsonValue::Number(1))]),
        ),
        (r#""\"\\\nλ""#, JsonValue::String("\"\\\nλ".into())),
    ];
    for (value, expected) in rows {
        let text = with("formatter", &format!(r#"null,"evidence":{value}"#));
        let config = decode_config(&text).unwrap();
        assert_eq!(config.evidence, Some(expected), "{value}");
        assert_eq!(decode_config(&encode_config(&config)), Ok(config), "{value}");
    }
}

#[test]
fn receipts_are_written_last_after_save_refuse_only_when_set() {
    let start = "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\
                 \"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
                 \"formatter\":null,\"save_refuse\":[\"*.pem\"]";
    let rows = [
        (None, format!("{start}}}\n")),
        (Some(Vec::new()), format!("{start},\"receipts\":[]}}\n")),
        (
            Some(strings(&["validation/jin/**", "*.r"])),
            format!("{start},\"receipts\":[\"validation/jin/**\",\"*.r\"]}}\n"),
        ),
    ];
    for (receipts, expected) in rows {
        let mut config = bare();
        config.save_refuse = Some(strings(&["*.pem"]));
        config.receipts = receipts;
        assert_eq!(encode_config(&config), expected, "{:?}", config.receipts);
    }
}

#[test]
fn moot_is_written_last_after_receipts_only_when_set() {
    let start = "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"zones\":{},\
                 \"root_files\":[],\"build_dirs\":[\"target\"],\"cap_bytes\":104857600,\"floor_bytes\":0,\
                 \"formatter\":null,\"receipts\":[\"*.r\"]";
    let rows = [
        (None, format!("{start}}}\n")),
        (Some(true), format!("{start},\"moot\":true}}\n")),
        (Some(false), format!("{start},\"moot\":false}}\n")),
    ];
    for (moot, expected) in rows {
        let mut config = bare();
        config.receipts = Some(strings(&["*.r"]));
        config.moot = moot;
        assert_eq!(encode_config(&config), expected, "{moot:?}");
    }
}

#[test]
fn strings_are_escaped_and_stay_on_one_line() {
    let mut config = bare();
    config.remote = Some("a\"b\nc".to_string());
    let text = encode_config(&config);
    assert!(text.contains(r#""remote":"a\"b\nc""#), "{text}");
    assert_eq!(text.matches('\n').count(), 1);
    assert!(text.ends_with("}\n"));
}
