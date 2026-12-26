use std::path::PathBuf;

use wuji_types::StatusPaths;

use super::changed_or_untracked;

type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], &'a [&'a str], &'a [&'a str]);

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

#[test]
fn changed_or_untracked_merges_both_lists_sorted_once_without_conflicted() {
    let rows: [Row; 3] = [
        ("empty", &[], &[], &[], &[]),
        (
            "overlapping out of order",
            &["z.txt", "a.txt", "same.txt"],
            &["same.txt", "b.txt"],
            &[],
            &["a.txt", "b.txt", "same.txt", "z.txt"],
        ),
        ("conflicted only", &[], &[], &["conflict.txt"], &[]),
    ];
    for (case, changed, untracked, conflicted, expected) in rows {
        let status =
            StatusPaths { changed: paths(changed), untracked: paths(untracked), conflicted: paths(conflicted) };
        assert_eq!(changed_or_untracked(&status), paths(expected), "{case}");
    }
}
