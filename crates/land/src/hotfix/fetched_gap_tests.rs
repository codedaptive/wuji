// codechi:test zut
//! fetched_gap: F carrying both lists, only the publish names, only the hotfix names, or neither.

use super::fetched_gap;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

/// (case, publish names F lacks, hotfix names F lacks, expected)
type Row = (&'static str, Vec<&'static str>, Vec<&'static str>, Option<Vec<&'static str>>);

#[test]
fn fetched_gap_rows() {
    let rows: Vec<Row> = vec![
        ("carries both", vec![], vec![], None),
        ("carries the publish names", vec![], vec!["hotfix-proof"], None),
        ("carries the hotfix names", vec!["publish-proof"], vec![], None),
        ("carries neither", vec!["b", "a"], vec!["hotfix-proof"], Some(vec!["b", "a"])),
    ];
    for (case, publish, hotfix, expected) in rows {
        assert_eq!(fetched_gap(names(&publish), &names(&hotfix)), expected.map(|list| names(&list)), "{case}");
    }
}
