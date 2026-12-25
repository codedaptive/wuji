// codechi:test zut
use wuji_types::{CheckoutRecord, Oid};

use super::add_checkout_paths;

#[test]
fn add_checkout_paths_appends_new_paths_and_skips_held_ones() {
    let record = CheckoutRecord {
        branch: "refs/heads/topic".into(),
        parent: "refs/heads/main".into(),
        base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        paths: vec!["src".into(), "docs".into()],
        actor: "writer".into(),
    };
    for (name, paths, expected, added) in [
        ("whole tree", vec!["."], vec!["src", "docs", "."], vec!["."]),
        ("held", vec!["docs", "src"], vec!["src", "docs"], vec![]),
        (
            "first occurrence in input order",
            vec!["tests", "src", "api", "tests"],
            vec!["src", "docs", "tests", "api"],
            vec!["tests", "api"],
        ),
    ] {
        let paths: Vec<_> = paths.into_iter().map(String::from).collect();
        let (updated, new) = add_checkout_paths(&record, &paths);
        assert_eq!(updated.paths, expected, "{name}");
        assert_eq!(new, added, "{name}");
    }
}
