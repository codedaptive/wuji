// codechi:test zut
use std::path::{Path, PathBuf};

use crate::path_text::path_text;

/// A name `to_str` cannot convert: a lone 0xE9 byte on Unix, a lone surrogate on Windows.
#[cfg(unix)]
fn not_unicode_name() -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(b"caf\xe9.txt"))
}

#[cfg(windows)]
fn not_unicode_name() -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_wide(&[0x61, 0xD800, 0x62]))
}

#[test]
fn converts_path_to_text() {
    let rows: Vec<(&str, PathBuf, Option<&str>)> = vec![
        ("spaces", PathBuf::from("dir/a b.txt"), Some("dir/a b.txt")),
        ("leading dash", PathBuf::from("-x"), Some("-x")),
        ("a nested path joins with '/'", Path::new("a").join("b"), Some("a/b")),
        ("a trailing separator is kept", PathBuf::from("a/"), Some("a/")),
        ("a '.' part is kept", PathBuf::from("./a"), Some("./a")),
        ("a '.' part in the middle is kept", PathBuf::from("a/./b"), Some("a/./b")),
        #[cfg(windows)]
        ("a backslash is a separator on Windows", PathBuf::from("a\\b"), Some("a/b")),
        #[cfg(unix)]
        ("a backslash is a name character on Unix", PathBuf::from("a\\b"), Some("a\\b")),
        ("a path not UTF-8 is refused", not_unicode_name(), None),
    ];
    for (name, path, expected) in rows {
        let actual = path_text(&path);
        match expected {
            Some(text) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), text, "{name}"),
            None => {
                let err = actual.expect_err(name);
                assert_eq!(err.code, None, "{name}");
                assert_eq!(err.args, Vec::<String>::new(), "{name}");
                assert!(err.stderr.starts_with("not a UTF-8 path"), "{name}: {}", err.stderr);
            }
        }
    }
}
