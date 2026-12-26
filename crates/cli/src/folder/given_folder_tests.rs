// codechi:test zut
use std::path::PathBuf;

use super::given_folder;

#[test]
fn given_folder_is_the_path_of_a_verb_that_acts_on_a_standing_folder() {
    let rows: Vec<(&str, &[&str], Option<&str>)> = vec![
        ("release", &["release", "/w/r"], Some("/w/r")),
        ("widen", &["widen", "/w/r", "src"], Some("/w/r")),
        ("narrow", &["narrow", "/w/r"], Some("/w/r")),
        ("refresh", &["refresh", "/w/zone", "--with", "web"], Some("/w/zone")),
        ("remove", &["remove", "--drop", "/w/fix"], Some("/w/fix")),
        ("zone", &["zone", "core", "/w/core"], None),
        ("new", &["new", "/w/a", "--parent", "main", "--branch", "work-a", "--paths", "src"], None),
        ("request", &["request", "core", "fix-1", "/w/fix", "--paths", "src"], None),
        ("restart", &["restart", "core", "--start", "main"], None),
        ("attempts", &["attempts", "3", "/w/tries"], None),
        ("keep", &["keep", "2"], None),
        ("drop", &["drop"], None),
        ("unparsable", &["release", "/w/r", "extra"], None),
    ];
    for (name, words, expected) in rows {
        let rest: Vec<String> = words.iter().map(ToString::to_string).collect();
        assert_eq!(given_folder(&rest), expected.map(PathBuf::from), "{name}");
    }
}
