// codechi:test zut
use super::checkout_need_paths;

#[test]
fn a_checkouts_need_paths_are_cleaned_once_each_in_order_and_take_the_whole_tree() {
    let rows: [(&[&str], &[&str]); 4] = [
        (&["src/", "docs", "src"], &["src", "docs"]),
        (&["."], &["."]),
        (&["docs", "./", "."], &["docs", "."]),
        (&["/", "docs"], &["docs"]),
    ];
    for (raw, expected) in rows {
        let raw: Vec<String> = raw.iter().map(ToString::to_string).collect();
        assert_eq!(checkout_need_paths(&raw), expected, "{raw:?}");
    }
}
