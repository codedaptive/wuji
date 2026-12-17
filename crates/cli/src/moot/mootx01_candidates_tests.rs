// codechi:test zut
//! mootx01_candidates: absolute PATH entries only, in order; "mootx01" off Windows, "mootx01.exe" alone on it.

use std::ffi::OsStr;
use std::path::PathBuf;

use super::mootx01_candidates;

/// PATH, windows, the candidates in order.
type Row = (Option<&'static str>, bool, &'static [&'static str]);

// The rows are Unix PATH values (':' between entries, '/'-rooted entries), which split_paths reads only off Windows.
#[cfg(unix)]
#[test]
fn absolute_entries_in_order() {
    let rows: [Row; 4] = [
        (None, false, &[]),
        (Some(""), false, &[]),
        (Some("/b:rel::/a"), false, &["/b/mootx01", "/a/mootx01"]),
        (Some("/a:/b"), true, &["/a/mootx01.exe", "/b/mootx01.exe"]),
    ];
    for (path, windows, expected) in rows {
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        assert_eq!(mootx01_candidates(path.map(OsStr::new), windows), expected, "PATH {path:?} windows {windows}");
    }
}
