// codechi:test zut

use super::resolution_pairs;
use wuji_types::Oid;
use std::path::PathBuf;

const COMMIT: &str = "1111111111111111111111111111111111111111";
const BLOB: &str = "2222222222222222222222222222222222222222";

#[test]
fn resolution_pairs_name_the_commit_then_each_resolved_path() {
    let blobs = [(PathBuf::from("src/a.rs"), Some(Oid::parse(BLOB).unwrap())), (PathBuf::from("b.txt"), None)];
    let pairs = resolution_pairs(&Oid::parse(COMMIT).unwrap(), &blobs);
    let expected = [
        ("resolution", "1111111111111111111111111111111111111111"),
        ("resolved src/a.rs", "2222222222222222222222222222222222222222"),
        ("resolved b.txt", "none"),
    ];
    assert_eq!(pairs, expected.map(|(name, value)| (name.to_string(), value.to_string())));
}
