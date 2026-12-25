// codechi:test rit
//! left_out_paths: the changed and untracked paths under a left-out folder, in path order, each once.

use std::path::PathBuf;

use wuji_types::StatusPaths;

use super::left_out_paths;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// A case: its name, the changed, untracked and conflicted paths, and the paths left out.
type Row = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

#[test]
fn the_changed_and_untracked_paths_under_a_left_out_folder_in_path_order() {
    let extra = vec!["dist".to_string()];
    let rows: [Row; 9] = [
        ("target at depth", &["crates/x/target/debug/a"], &[], &[], &["crates/x/target/debug/a"]),
        ("node_modules at top", &[], &["node_modules/pkg/i.js"], &[], &["node_modules/pkg/i.js"]),
        (".build", &["app/.build/out.o"], &[], &[], &["app/.build/out.o"]),
        ("an extra folder", &[], &["web/dist/bundle.js"], &[], &["web/dist/bundle.js"]),
        ("not left out", &["src/main.rs"], &["notes.txt"], &[], &[]),
        ("in both lists once", &["target/a"], &["target/a"], &[], &["target/a"]),
        ("sorted across lists", &["node_modules/y"], &["a/target/x"], &[], &["a/target/x", "node_modules/y"]),
        ("a file named target", &["src/target"], &["target"], &[], &[]),
        ("conflicted not read", &[], &[], &["target/c"], &[]),
    ];
    for (case, changed, untracked, conflicted, expected) in rows {
        let status =
            StatusPaths { changed: paths(changed), untracked: paths(untracked), conflicted: paths(conflicted) };
        assert_eq!(left_out_paths(&status, &extra), paths(expected), "{case}");
    }
}
