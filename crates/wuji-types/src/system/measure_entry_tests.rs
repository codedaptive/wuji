// codechi:test zut
use crate::{FsEntryKind::{File, Folder, Link, Other}, TreeSize};

#[test]
fn measure_entry() {
    let size = TreeSize { bytes: 10, newest: Some(5) };
    let empty = TreeSize { bytes: 0, newest: None };
    for (name, start, kind, len, mtime, bytes, newest) in [
        ("folder", size, Folder, 99, Some(8), 10, Some(8)),
        ("file", size, File, 7, Some(6), 17, Some(6)),
        ("link", size, Link, 4, Some(7), 14, Some(7)),
        ("other", size, Other, 3, Some(9), 13, Some(9)),
        ("saturation", size, File, u64::MAX, Some(8), u64::MAX, Some(8)),
        ("unknown mtime", size, File, 2, None, 12, Some(5)),
        ("older mtime", size, File, 1, Some(3), 11, Some(5)),
        ("first mtime", empty, File, 6, Some(0), 6, Some(0)),
    ] {
        assert_eq!(crate::measure_entry(start, kind, len, mtime), TreeSize { bytes, newest }, "{name}");
    }
}
