// codechi:test zut
//! extend_settled: each path once, in the order first settled.

use super::extend_settled;
use std::path::PathBuf;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// One row: its name, the paths already settled, the paths added, the paths expected after.
type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], &'a [&'a str]);

#[test]
fn each_path_once_in_the_order_first_settled() {
    let rows: [Row; 5] = [
        ("empty into", &[], &["b.lock", "a.lock"], &["b.lock", "a.lock"]),
        ("empty more", &["a.lock"], &[], &["a.lock"]),
        ("overlap", &["a.lock", "b.lock"], &["c.lock", "a.lock"], &["a.lock", "b.lock", "c.lock"]),
        ("duplicates within more", &[], &["c.lock", "c.lock", "a.lock"], &["c.lock", "a.lock"]),
        ("order kept", &["z.lock"], &["y.lock", "x.lock"], &["z.lock", "y.lock", "x.lock"]),
    ];
    for (name, into, more, expected) in rows {
        let mut into = paths(into);
        extend_settled(&mut into, paths(more));
        assert_eq!(into, paths(expected), "{name}");
    }
}
