// codechi:test zut

use std::collections::BTreeMap;

use super::unknown_zone_report;
use crate::report::shell_word_for;
use verbs::config::{Config, ZoneConfig};
use verbs::report::{fill_next_words, ExitCode};

#[test]
fn a_zone_not_in_the_config_is_refused_with_zone_set_add_next() {
    let config = Config {
        origin_branch: Some("main".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::from([("core".to_string(), ZoneConfig { paths: vec!["src".to_string()] })]),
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
    };
    assert_eq!(
        unknown_zone_report("docs", &config).lines,
        ["zone docs is not in the Wuji config, whose zones are: core", "nothing was made"]
    );
    let rows = [
        ("docs", "ccwuji zone set docs=<path>[,<path>...] --add --actor <name>, then repeat"),
        ("my docs", "ccwuji zone set 'my docs'=<path>[,<path>...] --add --actor <name>, then repeat"),
    ];
    for (zone, expected) in rows {
        let report = unknown_zone_report(zone, &config);
        let next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Refused, "refused"), "{zone}");
        assert_eq!(next, expected, "{zone}");
    }
}
