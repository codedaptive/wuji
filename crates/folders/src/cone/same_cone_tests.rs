// codechi:test zut
//! same_cone: the same set of folders, order and repeats ignored.

use super::same_cone;

fn strings(given: &[&str]) -> Vec<String> {
    given.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_same_set_of_folders_is_the_same_cone_whatever_its_order_and_repeats() {
    let rows: [(&str, &[&str], &[&str], bool); 7] = [
        ("both empty", &[], &[], true),
        ("same order", &["a", "b"], &["a", "b"], true),
        ("other order", &["b", "a"], &["a", "b"], true),
        ("a repeat", &["a", "b"], &["b", "a", "a"], true),
        ("one more folder", &["a"], &["a", "b"], false),
        ("one fewer folder", &["a", "b"], &["a"], false),
        ("a nested folder is another folder", &["a"], &["a/b"], false),
    ];
    for (case, listed, cone, expected) in rows {
        assert_eq!(same_cone(&strings(listed), &strings(cone)), expected, "{case}");
    }
}
