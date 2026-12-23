// codechi:test zut
use crate::realpath_forgiving;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

#[test]
fn realpath_forgiving_keeps_the_missing_tail_past_the_resolved_prefix() {
    let prefixes = BTreeMap::from([
        (Path::new("/r"), "/r"),
        (Path::new("/r/link"), "/r/real"),
        (Path::new("/r/real/sub/.."), "/r/real"),
    ]);
    for (given, want) in [
        ("/r/link/gone/tail", "/r/real/gone/tail"),
        ("/r/real/sub/../gone", "/r/real/gone"),
        ("/r/link", "/r/real"),
        ("other/./gone/../tail", "other/./gone/../tail"),
        #[cfg(windows)]
        (r"C:\missing\tail", "C:/missing/tail"),
    ] {
        let answer = realpath_forgiving(Path::new(given), |prefix| {
            prefixes.get(prefix).copied().map(PathBuf::from).ok_or_else(|| io::ErrorKind::NotFound.into())
        });
        assert_eq!(answer.to_str(), Some(want), "{given}");
    }
}
