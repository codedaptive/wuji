// codechi:test zut
//! unlisted_cone: the cone folders neither listed nor under a listed folder, in the cone's order.

use super::unlisted_cone;

fn strings(given: &[&str]) -> Vec<String> {
    given.iter().map(|s| s.to_string()).collect()
}

/// One row: the case's name, the listed folders, the cone asked for, and the folders expected back.
type Row = (&'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

#[test]
fn only_folders_neither_listed_nor_under_a_listed_folder_are_left() {
    let rows: [Row; 7] = [
        ("nothing listed", &[], &["b", "a"], &["b", "a"]),
        ("already listed", &["a", "b"], &["a"], &[]),
        ("under a listed folder", &["a"], &["a/b", "a/b/c"], &[]),
        ("a shared prefix is not under", &["a"], &["ab", "a-b"], &["ab", "a-b"]),
        ("a parent of a listed folder", &["a/b"], &["a"], &["a"]),
        ("mixed, cone order kept", &["kit/zone", "needed"], &["other", "kit/zone/x", "kits", "needed"], &["other", "kits"]),
        ("empty cone", &["a"], &[], &[]),
    ];
    for (case, listed, cone, expected) in rows {
        assert_eq!(unlisted_cone(&strings(listed), &strings(cone)), strings(expected), "{case}");
    }
}
