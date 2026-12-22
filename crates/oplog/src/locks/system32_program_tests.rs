// codechi:test zut
//! Where a Windows system program lives: only an absolute SystemRoot gives a path.

use std::ffi::OsStr;

use super::system32_program;

#[test]
fn system32_program_needs_an_absolute_root() {
    let root = std::env::temp_dir();
    // (case, system_root, expected)
    let cases = [
        ("unset", None, None),
        ("empty", Some(OsStr::new("")), None),
        ("relative", Some(OsStr::new("relative/dir")), None),
        ("absolute", Some(root.as_os_str()), Some(root.join("System32").join("tasklist.exe"))),
    ];
    for (case, system_root, expected) in cases {
        assert_eq!(system32_program(system_root, "tasklist.exe"), expected, "case: {case}");
    }
}
