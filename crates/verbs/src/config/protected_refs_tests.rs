// codechi:test rit
use std::collections::BTreeMap;

use wuji_types::ProtectedRef;

use super::{protected_refs, Config};

#[test]
fn origin_when_set_precedes_guard_branches_in_file_order() {
    let config = Config {
        origin_branch: Some("release/1".to_string()),
        integration_branch: Some("integration".to_string()),
        remote: Some("origin".to_string()),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 1,
        floor_bytes: 1,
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
    let mut no_origin = config.clone();
    no_origin.origin_branch = None;
    let origin = ProtectedRef { refname: "refs/heads/release/1".into(), by: "Wuji config origin_branch".into() };
    for (config, names, expected) in [
        (&config, vec![], vec![origin.clone()]),
        (&no_origin, vec![], vec![]),
        (
            &no_origin,
            vec!["stable".into()],
            vec![ProtectedRef { refname: "refs/heads/stable".into(), by: "Wuji guard.json protected".into() }],
        ),
        (
            &config,
            vec!["stable".into(), "release/2".into()],
            vec![
                origin,
                ProtectedRef { refname: "refs/heads/stable".into(), by: "Wuji guard.json protected".into() },
                ProtectedRef { refname: "refs/heads/release/2".into(), by: "Wuji guard.json protected".into() },
            ],
        ),
    ] {
        assert_eq!(protected_refs(config, &names), expected, "origin: {:?}, guard names: {names:?}", config.origin_branch);
    }
}
