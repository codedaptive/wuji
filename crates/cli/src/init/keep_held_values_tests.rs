// codechi:test zut

use super::keep_held_values;
use verbs::config::{default_config, Config};
use wuji_types::JsonValue;

fn named(origin: Option<&str>, integration: Option<&str>, remote: Option<&str>) -> Config {
    Config {
        origin_branch: origin.map(str::to_string),
        integration_branch: integration.map(str::to_string),
        remote: remote.map(str::to_string),
        ..default_config()
    }
}

#[test]
fn a_name_left_out_keeps_the_held_one_and_a_name_given_stands() {
    let held = named(Some("main"), Some("integration"), Some("origin"));
    let rows = [
        (named(None, None, None), &held, held.clone()),
        (named(Some("trunk"), None, None), &held, named(Some("trunk"), Some("integration"), Some("origin"))),
        (named(None, Some("int"), None), &held, named(Some("main"), Some("int"), Some("origin"))),
        (named(None, None, Some("up")), &held, named(Some("main"), Some("integration"), Some("up"))),
        (named(None, None, Some("up")), &default_config(), named(None, None, Some("up"))),
        (named(None, None, None), &default_config(), named(None, None, None)),
    ];
    for (mut config, held, expected) in rows {
        let given = config.clone();
        keep_held_values(&mut config, held);
        assert_eq!(config, expected, "{given:?}");
    }
}

#[test]
fn the_other_optional_keys_left_out_keep_the_held_ones() {
    let held = Config {
        evidence: Some(JsonValue::Object(vec![("custom".to_string(), JsonValue::Null)])),
        receipts: Some(vec!["*.receipt".to_string()]),
        moot: Some(true),
        checkpoint_remote: Some("cloud".to_string()),
        join_wait_seconds: Some(7),
        ..default_config()
    };
    let mut left_out = default_config();
    keep_held_values(&mut left_out, &held);
    assert_eq!(left_out, held);

    let given = Config {
        receipts: Some(Vec::new()),
        moot: Some(false),
        checkpoint_remote: Some("backup".to_string()),
        ..default_config()
    };
    let mut config = given.clone();
    keep_held_values(&mut config, &held);
    assert_eq!(config, Config { evidence: held.evidence, join_wait_seconds: Some(7), ..given });
}
