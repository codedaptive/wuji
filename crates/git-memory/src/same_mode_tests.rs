// codechi:test zut
use wuji_types::TreeEntryKind::{ExecutableFile, File, Link};

#[test]
fn same_mode() {
    for (walked, kind, tracked, expected) in [
        (None, Link, true, true),
        (Some(File), Link, true, true),
        (Some(File), Link, false, false),
        (Some(ExecutableFile), File, true, false),
        (Some(File), File, false, true),
        (Some(Link), File, true, false),
    ] {
        assert_eq!(crate::same_mode::same_mode(walked, kind, tracked), expected, "{walked:?} {kind:?} {tracked}");
    }
}
