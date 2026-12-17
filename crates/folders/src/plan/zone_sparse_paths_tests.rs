// codechi:test zut
//! zone_sparse_paths: two empty lists are taken as the empty cone; anything else is sparse_paths' answer.

use super::zone_sparse_paths;

fn list(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

#[test]
fn takes_two_empty_lists_as_the_empty_cone() {
    assert_eq!(zone_sparse_paths(&[], &[]).unwrap(), Vec::<String>::new());
}

#[test]
fn otherwise_answers_as_sparse_paths() {
    let cone = zone_sparse_paths(&list(&["crates/gitio/", "Makefile"]), &list(&["a/b", "Makefile"]));
    assert_eq!(cone.unwrap(), list(&["Makefile", "a/b", "crates/gitio"]));
}

#[test]
fn still_refuses_a_bad_path() {
    assert_eq!(
        zone_sparse_paths(&list(&["../up"]), &[]).unwrap_err().reason,
        "sparse path \"../up\" has a \".\", \"..\" or empty component"
    );
}
