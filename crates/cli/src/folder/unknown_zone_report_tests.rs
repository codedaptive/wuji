// codechi:test zit
//! unknown_zone_report: a zone the config does not name is refused exit 3, its next init's --replace command with
//! the zone added, the zone one word of it (compared as a POSIX shell prints it: fill_next_words with shell_word_for
//! for POSIX).

use std::collections::BTreeMap;

use super::unknown_zone_report;
use crate::config::{Config, ZoneConfig};
use crate::report::{fill_next_words, shell_word_for, ExitCode};

#[test]
fn a_zone_not_in_the_config_is_refused_with_init_replace_next() {
    let config = Config {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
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
        merge: Default::default(),
    };
    let rows = [("docs", "--zone docs=<path>"), ("my docs", "--zone 'my docs'=<path>")];
    for (zone, zone_option) in rows {
        let report = unknown_zone_report(zone, &config);
        let next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Refused, "refused"), "{zone}");
        assert!(next.starts_with("ccwuji init --replace"), "{next}");
        assert!(next.contains(zone_option), "{next}");
    }
}
