// codechi:test zut

use super::same_cone;

fn strings(given: &[&str]) -> Vec<String> {
    given.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_same_set_of_folders_is_the_same_cone_whatever_its_order_and_repeats() {
    let rows: [(&str, &[&str], &[&str], bool); 11] = [
        ("both empty", &[], &[], true),
        ("same order", &["a", "b"], &["a", "b"], true),
        ("other order", &["b", "a"], &["a", "b"], true),
        ("a repeat", &["a", "b"], &["b", "a", "a"], true),
        ("one more folder", &["a"], &["a", "b"], false),
        ("one fewer folder", &["a", "b"], &["a"], false),
        ("a nested folder is another folder", &["a"], &["a/b"], false),
        ("a nested path under a listed folder", &["a"], &["a", "a/b"], true),
        ("a nested path listed first", &["a"], &["a/b", "a"], true),
        ("a listed child is not its parent", &["a/b"], &["a", "a/b"], false),
        ("paths nested two deep", &["a"], &["a", "a/b", "a/b/c"], true),
    ];
    for (case, listed, cone, expected) in rows {
        assert_eq!(same_cone(&strings(listed), &strings(cone)), expected, "{case}");
    }
}
