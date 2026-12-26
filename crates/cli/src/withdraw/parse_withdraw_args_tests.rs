// codechi:test zit
use std::collections::BTreeMap;

use super::parse_withdraw_args;
use verbs::config::{Config, ZoneConfig};

fn config() -> Config {
    Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([
            ("a".to_string(), ZoneConfig { paths: vec!["src/a".to_string()] }),
            ("b".to_string(), ZoneConfig { paths: vec!["src/b".to_string()] }),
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
        checkpoint_remote: None,
        merge: Default::default(),
    }
}

#[test]
fn each_line_is_its_zone_or_its_reason() {
    for (line, expected) in [
        (&["b"][..], Ok(("b", None))),
        (&[][..], Err("withdraw needs a zone")),
        (&["a", "b"], Err("unexpected word \"b\" after the zone")),
        (&["c"], Err("unknown zone \"c\": the config names a, b")),
        (&["a", "--only", "r1"], Ok(("a", Some("r1")))),
        (&["--only", "r1", "a"], Ok(("a", Some("r1")))),
        (&["a", "--only=r1"], Ok(("a", Some("r1")))),
        (&["--only=r1", "b"], Ok(("b", Some("r1")))),
        (&["a", "--only", "r1", "--only", "r1"], Err("--only is given twice")),
        (&["a", "--only=r1", "--only=r2"], Err("--only is given twice")),
        (&["a", "--only"], Err("--only needs a request name")),
        (&["a", "--only="], Err("--only needs a request name")),
        (&["a", "--only", ""], Err("--only needs a request name")),
        (&["a", "--only", " \t"], Err("--only needs a request name")),
        (&["a", "--only=  "], Err("--only needs a request name")),
        (&["a", "--only", "r1", "extra"], Err("unexpected word \"extra\" after the zone")),
        (&["--only", "r1"], Err("withdraw needs a zone")),
        (&["c", "--only", "r1"], Err("unknown zone \"c\": the config names a, b")),
    ] {
        let words: Vec<String> = line.iter().map(|word| word.to_string()).collect();
        let expected = expected
            .map(|(zone, request)| (zone.to_string(), request.map(str::to_string)))
            .map_err(str::to_string);
        assert_eq!(parse_withdraw_args(&words, &config()), expected, "{line:?}");
    }
}
