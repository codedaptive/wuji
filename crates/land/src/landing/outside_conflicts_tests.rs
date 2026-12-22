// codechi:test zut
//! outside_conflicts: every changed path inside the conflicts names nothing; a path outside is named; several outside
//! keep the changed paths' order.

use super::outside_conflicts;
use std::path::PathBuf;

/// A case's name, the changed paths, the conflicted files and the paths expected outside.
type Case = (&'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

#[test]
fn outside_conflicts_names_changed_paths_not_conflicted() {
    let cases: [Case; 3] = [
        ("all inside", &["a.txt", "b.txt"], &["b.txt", "a.txt"], &[]),
        ("one outside", &["a.txt", "x.txt"], &["a.txt"], &["x.txt"]),
        ("order kept", &["z.txt", "a.txt", "m.txt"], &["a.txt"], &["z.txt", "m.txt"]),
    ];
    for (case, changed, files, expected) in cases {
        let paths = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(outside_conflicts(&paths(changed), &paths(files)), paths(expected), "{case}");
    }
}
