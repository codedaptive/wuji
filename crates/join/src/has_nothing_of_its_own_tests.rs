// codechi:test zut
use crate::has_nothing_of_its_own::has_nothing_of_its_own;
use wuji_types::Oid;

#[test]
fn has_nothing_of_its_own_rows() {
    let mut failures = Vec::new();
    for (label, tip, base, has_commits, expected) in [
        ("same tree with commits", "1111111111111111111111111111111111111111", "1111111111111111111111111111111111111111", true, true),
        ("same tree without commits", "1111111111111111111111111111111111111111", "1111111111111111111111111111111111111111", false, false),
        ("different trees with commits", "2222222222222222222222222222222222222222", "1111111111111111111111111111111111111111", true, false),
        ("different trees without commits", "2222222222222222222222222222222222222222", "1111111111111111111111111111111111111111", false, false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let tip = Oid::parse(tip).unwrap();
            let base = Oid::parse(base).unwrap();
            assert_eq!(has_nothing_of_its_own(&tip, &base, has_commits), expected, "{label}");
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
