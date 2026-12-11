//! mootx01_candidates: absolute PATH entries only, in order; on Windows one file per PATHEXT extension, ".EXE" when
//! PATHEXT is unset and none when it is set but empty.

use std::ffi::OsStr;
use std::path::PathBuf;

use super::mootx01_candidates;

/// PATH, PATHEXT, windows, the candidates in order.
type Row = (Option<&'static str>, Option<&'static str>, bool, &'static [&'static str]);

// The rows are Unix PATH values (':' between entries, '/'-rooted entries), which split_paths reads only off Windows.
#[cfg(unix)]
#[test]
fn absolute_entries_in_order() {
    let rows: [Row; 8] = [
        (None, None, false, &[]),
        (Some(""), None, false, &[]),
        (Some("/b:rel::/a"), None, false, &["/b/mootx01", "/a/mootx01"]),
        (Some("/a:/b"), Some(".EXE;.CMD"), false, &["/a/mootx01", "/b/mootx01"]),
        (Some("/a:/b"), Some(".EXE;;.Cmd"), true, &["/a/mootx01.exe", "/a/mootx01.cmd", "/b/mootx01.exe", "/b/mootx01.cmd"]),
        (Some("/a:/b"), None, true, &["/a/mootx01.exe", "/b/mootx01.exe"]),
        (Some("rel:/a"), Some(""), true, &[]),
        (Some("/a"), Some(";"), true, &[]),
    ];
    for (path, pathext, windows, expected) in rows {
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        assert_eq!(
            mootx01_candidates(path.map(OsStr::new), pathext.map(OsStr::new), windows),
            expected,
            "PATH {path:?} PATHEXT {pathext:?} windows {windows}"
        );
    }
}
