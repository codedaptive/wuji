// codechi:test rit
use std::collections::BTreeMap;

use wuji_types::ProtectedRef;

use super::{protected_refs, Config};

#[test]
fn origin_precedes_guard_branches_in_file_order() {
    let config = Config {
        origin_branch: "release/1".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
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
    let origin = ProtectedRef { refname: "refs/heads/release/1".into(), by: "Wuji config origin_branch".into() };
    for (names, expected) in [
        (vec![], vec![origin.clone()]),
        (
            vec!["stable".into(), "release/2".into()],
            vec![
                origin,
                ProtectedRef { refname: "refs/heads/stable".into(), by: "Wuji guard.json protected".into() },
                ProtectedRef { refname: "refs/heads/release/2".into(), by: "Wuji guard.json protected".into() },
            ],
        ),
    ] {
        assert_eq!(protected_refs(&config, &names), expected, "guard names: {names:?}");
    }
}
