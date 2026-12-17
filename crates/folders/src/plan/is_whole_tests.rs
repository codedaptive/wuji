// codechi:test zut
//! is_whole: true exactly when some path is ".".

use super::is_whole;

#[test]
fn whole_when_a_path_is_dot() {
    let rows: [(&[&str], bool); 6] = [
        (&["."], true),
        (&["src", "."], true),
        (&[], false),
        (&["src", "docs"], false),
        (&[".github", "./"], false),
        (&["a/."], false),
    ];
    for (paths, whole) in rows {
        let paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
        assert_eq!(is_whole(&paths), whole, "{paths:?}");
    }
}

#[test]
fn reads_both_record_lists() {
    let work_order = ["src".to_string()];
    let needed = [".".to_string()];
    assert!(is_whole(work_order.iter().chain(&needed)));
}
