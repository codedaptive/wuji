// codechi:test rit
use wuji_types::LandRefs;

use super::guard_refs_for;
use verbs::config::{default_config, Config};

#[test]
fn guard_refs_for_gives_the_three_names_or_refuses_naming_the_absent_key() {
    let all_set = Config {
        origin_branch: Some("release".to_string()),
        integration_branch: Some("develop".to_string()),
        remote: Some("upstream".to_string()),
        ..default_config()
    };
    let refs = LandRefs {
        origin_branch: "release".to_string(),
        integration_branch: "develop".to_string(),
        remote: "upstream".to_string(),
    };
    let refused = |line: &str| Err(("bad-config".to_string(), line.to_string()));
    let rows = [
        ("all set", all_set.clone(), Ok(refs)),
        (
            "no origin_branch",
            Config { origin_branch: None, ..all_set.clone() },
            refused("origin_branch is not set in the Wuji config"),
        ),
        (
            "no integration_branch",
            Config { integration_branch: None, ..all_set.clone() },
            refused("integration_branch is not set in the Wuji config"),
        ),
        ("no remote", Config { remote: None, ..all_set }, refused("remote is not set in the Wuji config")),
    ];
    for (name, config, expected) in rows {
        let found = guard_refs_for(&config, "land").map_err(|report| (report.outcome, report.lines[0].clone()));
        assert_eq!(found, expected, "{name}");
    }
}
