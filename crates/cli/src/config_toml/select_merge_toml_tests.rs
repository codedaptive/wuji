// codechi:test zut
use std::path::PathBuf;

use super::select_merge_toml;

type Pairs = Option<Result<Vec<(String, String)>, String>>;

fn pairs(entries: &[(&str, &str)]) -> Pairs {
    Some(Ok(entries.iter().map(|(file, table)| (file.to_string(), table.to_string())).collect()))
}

fn bad(reason: &str) -> Pairs {
    Some(Err(reason.to_string()))
}

#[test]
fn select_merge_toml_takes_the_only_file_the_new_of_equal_maps_or_the_invalid_one() {
    let one = pairs(&[("a.md", "t"), ("b.md", "u")]);
    let reordered = pairs(&[("b.md", "u"), ("a.md", "t")]);
    for (legacy, current, path, expected) in [
        (None, None, "new.toml", None),
        (one.clone(), None, "old.toml", one.clone()),
        (None, one.clone(), "new.toml", one.clone()),
        (one.clone(), reordered.clone(), "new.toml", reordered.clone()),
        (bad("x"), one.clone(), "old.toml", bad("x")),
        (one.clone(), bad("y"), "new.toml", bad("y")),
    ] {
        let selected = select_merge_toml(("old.toml".into(), legacy), ("new.toml".into(), current));
        assert_eq!(selected, (PathBuf::from(path), expected));
    }
}

#[test]
fn select_merge_toml_refuses_differing_maps_naming_both_files() {
    let old = pairs(&[("a.md", "t")]);
    for new in [pairs(&[("a.md", "u")]), pairs(&[("a.md", "t"), ("b.md", "u")]), pairs(&[])] {
        let (path, result) = select_merge_toml(("old.toml".into(), old.clone()), ("new.toml".into(), new));
        assert_eq!(path, PathBuf::from("new.toml"));
        assert!(matches!(result, Some(Err(reason)) if reason.contains("old.toml")));
    }
}
