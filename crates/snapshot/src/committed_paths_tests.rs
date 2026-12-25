// codechi:test zit
use crate::committed_paths::committed_paths;
use wuji_types::{SavedChange, SavedPath};
use std::path::PathBuf;

type Entries<'a> = &'a [(&'a str, SavedChange)];
/// One case: the saved list, the named paths, the list committed_paths keeps.
type Row<'a> = (Entries<'a>, &'a [&'a str], Entries<'a>);

fn entries(paths: &[(&str, SavedChange)]) -> Vec<SavedPath> {
    paths.iter().map(|(path, change)| SavedPath { path: PathBuf::from(path), change: *change }).collect()
}

#[test]
fn committed_paths_keeps_only_named_entries_in_saved_order() {
    use SavedChange::{Added, Deleted, Modified};
    let rows: &[Row] = &[
        (&[("src/b", Modified), ("src/a", Added), ("gone", Deleted)], &[],
         &[("src/b", Modified), ("src/a", Added), ("gone", Deleted)]),
        (&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["src"],
         &[("src/a", Added), ("src/b", Modified)]),
        (&[("src/a", Added), ("src/b", Modified), ("other", Deleted)], &["src/b"],
         &[("src/b", Modified)]),
        (&[("srcx/f", Added), ("other", Deleted)], &["src"], &[]),
        (&[("z", Deleted), ("src/a", Modified), ("a", Added)], &["a", "src", "z"],
         &[("z", Deleted), ("src/a", Modified), ("a", Added)]),
        (&[("p", Deleted), ("p/a", Added), ("q", Modified)], &["p"], &[("p", Deleted), ("p/a", Added)]),
        (&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["."],
         &[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)]),
        (&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["./src"],
         &[("src/a", Added), ("src/b", Modified)]),
        (&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["./src/a"], &[("src/a", Added)]),
    ];
    for (saved, named, expected) in rows {
        let named: Vec<PathBuf> = named.iter().map(PathBuf::from).collect();
        assert_eq!(committed_paths(entries(saved), &named), entries(expected), "named {named:?}, saved {saved:?}");
    }
}
