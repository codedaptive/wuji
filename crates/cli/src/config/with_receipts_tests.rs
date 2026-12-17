// codechi:test zit
//! with_receipts: which paths the matcher built from a Config literal's `receipts` list answers true for. Unit
//! tests: pure.

use std::collections::BTreeMap;
use std::path::Path;

use super::{with_receipts, Config};

fn config(receipts: Option<&[&str]>) -> Config {
    Config {
        origin_branch: "main".to_string(),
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
        receipts: receipts.map(|list| list.iter().map(|p| p.to_string()).collect()),
        moot: None,
    }
}

#[test]
fn with_receipts_matches_the_configured_patterns() {
    let rows: &[(&str, Option<&[&str]>, bool)] = &[
        ("a.receipt", None, false),
        ("a.receipt", Some(&[]), false),
        ("a.receipt", Some(&["*.receipt"]), true),
        ("src/a.receipt", Some(&["*.receipt"]), false),
        ("validation/jin/x/y.json", Some(&["validation/jin/**"]), true),
        ("keep.r", Some(&["**/*.r", "!keep.r"]), false),
        ("x/a.r", Some(&["**/*.r", "!keep.r"]), true),
    ];
    for (path, patterns, expected) in rows {
        let matched = with_receipts(&config(*patterns), |receipts| (receipts.0)(Path::new(path)));
        assert_eq!(matched, *expected, "path {path} with {patterns:?}");
    }
}
