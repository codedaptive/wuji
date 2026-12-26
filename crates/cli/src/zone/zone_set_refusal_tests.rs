// codechi:test zut

use std::collections::BTreeMap;

use super::zone_set_refusal;
use verbs::config::{Config, ZoneConfig};
use verbs::report::ExitCode;

fn config() -> Config {
    Config {
        origin_branch: Some("main".into()),
        integration_branch: Some("integration".into()),
        remote: Some("origin".into()),
        zones: BTreeMap::from([
            ("alpha".into(), ZoneConfig { paths: vec!["other".into()] }),
            ("core".into(), ZoneConfig { paths: vec!["src".into()] }),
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
fn zone_set_refusal_cases() {
    let rows = [("missing", "zone missing is not in the Wuji config, whose zones are: alpha, core")];
    for (zone, line) in rows {
        let report = zone_set_refusal(zone, &config());
        assert_eq!(report.exit, ExitCode::Refused, "{zone}");
        assert_eq!(report.outcome, "refused", "{zone}");
        assert_eq!(report.lines, vec![line.to_string(), "nothing was written".to_string()], "{zone}");
        assert!(report.next.ends_with(" --add"), "{zone}: {}", report.next);
    }
}
