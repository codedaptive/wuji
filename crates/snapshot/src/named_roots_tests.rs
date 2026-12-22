// codechi:test zut
use crate::named_roots::named_roots;
use std::{ffi::OsString, path::PathBuf};

#[test]
fn named_roots_removes_curdir_parts_in_input_order() {
    let rows: &[(&[&str], &[&str])] = &[
        (&["."], &[""]),
        (&["./src"], &["src"]),
        (&["./src/a"], &["src/a"]),
        (&["src/./a"], &["src/a"]),
        (&["src"], &["src"]),
        (&["src/a"], &["src/a"]),
        (&[], &[]),
        (&["./src/a", ".", "src/./b", "src"], &["src/a", "", "src/b", "src"]),
    ];
    for (input, expected) in rows {
        let paths: Vec<PathBuf> = input.iter().map(PathBuf::from).collect();
        let actual: Vec<OsString> = named_roots(&paths).into_iter().map(PathBuf::into_os_string).collect();
        let expected: Vec<OsString> = expected.iter().map(OsString::from).collect();
        assert_eq!(actual, expected, "input {input:?}");
    }
}
